"""Exercise the fixture generator in the task's isolated scratch directory."""

import base64
import json
from pathlib import Path
import runpy
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1] / 'conformance'
GEN = runpy.run_path(str(ROOT / 'gen/generate.py'))


class SegmentTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(dir=Path.cwd())
        self.addCleanup(temp.cleanup)
        self.out = Path(temp.name) / 'candidate'
        self.out.mkdir()
        self.ssl = GEN['OpenSsl'](temp.name)
        self.generator = GEN['Generator'](str(ROOT), str(self.out), self.ssl)

    def test_equal_bytes_share_only_within_a_role(self):
        segment = self.generator.segment
        first = segment('protected', b'YQ')
        self.assertEqual(first, segment('protected', b'YQ'))
        self.assertNotEqual(first, segment('signature', b'YQ'))
        self.assertEqual((self.out / first).read_bytes(), b'YQ')
        self.assertEqual(len(self.generator.written), 2)

    def test_conflicting_output_is_not_reused(self):
        path = self.generator.segment('protected', b'YQ')
        (self.out / path).write_bytes(b'Yg')
        with self.assertRaisesRegex(GEN['Failure'], 'conflicting segment bytes'):
            self.generator.segment('protected', b'YQ')

    def test_generation_matches_the_owned_tree(self):
        plan = json.loads((ROOT / 'gen/plan.json').read_bytes())
        gen = self.generator
        gen.payloads(plan['payloads'])
        for name, spec in plan['envelopes'].items():
            gen.envelope(name, spec)
        for name, spec in plan['bundles'].items():
            gen.bundle(name, spec)
        for variant in plan['variants']:
            gen.variant(variant)
        gen.builds(plan['builds'])
        gen.ownership()
        manifest = 'gen/ownership.json'
        expected = set(json.loads((ROOT / manifest).read_bytes())['files']) | {manifest}
        actual = {p.relative_to(self.out).as_posix() for p in self.out.rglob('*') if p.is_file()}
        self.assertEqual(actual, expected)
        for name in sorted(actual):
            self.assertTrue((ROOT / name).read_bytes() == (self.out / name).read_bytes(), name)

    def test_variant_uses_the_shared_namespace(self):
        plan = json.loads((ROOT / 'gen/plan.json').read_bytes())
        name = 'golden/envelope'
        spec = plan['envelopes'][name]
        signer = spec['signers'][0]
        self.generator.envelope(name, spec)
        self.generator.variant(dict(name='flip', envelope=name, signer=signer,
                                    alg='ES384', kind='signature-byte-flipped', offset=0))
        for suffix in ('', '-reversed'):
            recipe = self.out / f'recipes/{name}-flip{suffix}.json'
            fill = json.loads(recipe.read_bytes())['fill']
            self.assertEqual(fill['payload'], {'clear': spec['payload']})
            failed, = [e['signature'] for e in fill['signatures'] if e['signature']['expect'] == 'fails']
            digest = self.ssl.sha384_hex(str(self.out / failed['segment']))
            self.assertEqual(failed['segment'], f'segments/signature/{digest}.b64u')

    def test_a_second_signature_is_an_entry_more_that_verifies(self):
        plan = json.loads((ROOT / 'gen/plan.json').read_bytes())
        name = 'golden/envelope'
        spec = plan['envelopes'][name]
        signer = spec['signers'][0]
        self.generator.envelope(name, spec)
        self.generator.variant(dict(name='second', envelope=name, signer=signer,
                                    alg='ES384', kind='second-signature'))
        def entries(suffix):
            recipe = self.out / f'recipes/{name}{suffix}.json'
            return json.loads(recipe.read_bytes())['fill']['signatures']
        before, after = entries(''), entries('-second')
        self.assertEqual(entries('-second-reversed'), after[::-1])
        place = next(i for i, e in enumerate(before) if e['signature']['alg'] == 'ES384')
        self.assertEqual(len(after), len(before) + 1)
        added = after.pop(place + 1)
        self.assertEqual(after, before)
        first = before[place]
        self.assertEqual(added['protected'], first['protected'])
        paths = [e['signature'].pop('segment') for e in (first, added)]
        self.assertNotEqual(*paths)
        self.assertEqual(added['signature'], first['signature'])
        self.assertEqual(added['signature']['expect'], 'verifies')
        # OpenSSL verifies both over the one signing input.
        payload = GEN['b64u']((ROOT / spec['payload']).read_bytes())
        source = Path(self.ssl.scratch) / 'input'
        source.write_bytes((self.out / first['protected']['segment']).read_bytes() + b'.' + payload)
        key = str(ROOT / self.generator.signer(signer)['keys']['ES384']['private'])
        for path in paths:
            raw = base64.urlsafe_b64decode((self.out / path).read_bytes() + b'==')
            halves = [raw[:48].lstrip(b'\0'), raw[48:].lstrip(b'\0')]
            halves = [b'\0' + h if h[0] & 0x80 else h for h in halves]
            body = b''.join(b'\x02' + bytes([len(h)]) + h for h in halves)
            target = Path(self.ssl.scratch) / 'signature'
            target.write_bytes(b'\x30' + bytes([len(body)]) + body)
            said = self.ssl.run(['pkeyutl', '-verify', '-rawin', '-digest', 'sha384', '-inkey', key,
                                 '-keyform', 'DER', '-in', str(source), '-sigfile', str(target)])
            self.assertEqual(said, b'Signature Verified Successfully\n')

    def test_a_second_signature_is_asked_of_es384_alone(self):
        plan = json.loads((ROOT / 'gen/plan.json').read_bytes())
        name = 'golden/envelope'
        spec = dict(name='second', envelope=name, alg='ML-DSA-87', kind='second-signature',
                    signer=plan['envelopes'][name]['signers'][0])
        with self.assertRaisesRegex(GEN['Failure'], 'only an ES384 signature'):
            GEN['check_plan'](dict(plan, variants=[spec]))
        GEN['check_plan'](dict(plan, variants=[dict(spec, alg='ES384')]))


if __name__ == '__main__':
    unittest.main()
