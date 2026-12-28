"""Exercise the fixture generator in the task's isolated scratch directory."""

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


if __name__ == '__main__':
    unittest.main()
