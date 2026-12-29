"""The extraction of the ACVP files, on small documents and on the committed extract."""

import json
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import patch


api = runpy.run_path(str(Path(__file__).with_name('extract_acvp.py')))
committed = (Path(__file__).resolve().parents[1]
             / 'conformance/corpora/acvp/gen-val/json-files/ML-DSA-sigVer-FIPS204')


def group(number, parameters, **more):
    return {'tgId': number, 'parameterSet': parameters, **more, 'tests': [{'tcId': number * 10}]}


def files(*groups):
    results = [{'tgId': g['tgId'], 'tests': [{'tcId': g['tgId'] * 10, 'testPassed': True}]} for g in groups]
    return [json.dumps({'vsId': 1, 'testGroups': list(x), 'end': True}, indent=2).encode()
            for x in (groups, results)]


class Extract(unittest.TestCase):
    judged = [group(3, 'ML-DSA-87', preHash='pure'), group(5, 'ML-DSA-87', externalMu=False)]

    def test_only_whole_groups_leave(self):
        left_out = [group(1, 'ML-DSA-44'), group(4, 'ML-DSA-65', externalMu=False),
                    group(6, 'ML-DSA-87', externalMu=True)]
        order = [left_out[0], self.judged[0], left_out[1], self.judged[1], left_out[2]]
        self.assertEqual(api['extract'](*files(*order)), (*files(*self.judged), [3, 5]))

    def test_a_layout_that_does_not_come_back_is_refused(self):
        for place in (0, 1):
            inputs = files(*self.judged)
            inputs[place] = inputs[place].replace(b'"vsId": 1', b'"vsId":  1')
            with self.subTest(place=place), self.assertRaisesRegex(ValueError, 'does not give it back'):
                api['extract'](*inputs)

    def test_files_of_other_groups_are_refused(self):
        prompt, _ = files(*self.judged)
        _, results = files(self.judged[0])
        with self.assertRaisesRegex(ValueError, 'other groups'):
            api['extract'](prompt, results)

    def test_an_empty_extract_is_refused(self):
        with self.assertRaisesRegex(ValueError, 'no group is judged'):
            api['extract'](*files(group(1, 'ML-DSA-44')))

    def test_only_the_pinned_files_are_read(self):
        names = list(api['UPSTREAM'])
        inputs = files(group(1, 'ML-DSA-44'), *self.judged)
        def run(held):
            scratch = Path(tempfile.mkdtemp())
            for name, data in zip(names, held):
                (scratch / name).write_bytes(data)
            api['main']([*(str(scratch / name) for name in names), str(scratch / 'out')])
            return [(scratch / 'out' / name).read_bytes() for name in names]
        pins = {name: api['digest'](name, data) for name, data in zip(names, inputs)}
        with patch.dict(api['UPSTREAM'], pins):
            self.assertEqual(run(inputs), files(*self.judged))
            for place, name in enumerate(names):
                altered = list(inputs)
                altered[place] = altered[place].replace(b'"vsId": 1', b'"vsId": 2')
                self.assertEqual(len(altered[place]), len(inputs[place]))
                with self.subTest(name=name), self.assertRaisesRegex(ValueError, f'not the pinned upstream {name}'):
                    run(altered)

    def test_the_committed_files_are_an_extract(self):
        held = [(committed / name).read_bytes() for name in api['UPSTREAM']]
        self.assertEqual(api['extract'](*held), (*held, [5, 6, 12]))


if __name__ == '__main__':
    unittest.main()
