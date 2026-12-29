"""Keep, of the two pinned files of NIST ACVP, the test groups this format can
judge (record 0002, rule 9.4): ML-DSA-87, with a message.

    python3 -I scripts/extract_acvp.py <prompt.json> <expectedResults.json> <new directory>

The inputs are the files of the upstream commit, held to their digests.
Whole groups leave and nothing else changes: each input is first written
again whole and must come back byte for byte, so the extract is the upstream
text less the groups removed. Another input is refused.
"""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

UPSTREAM = {
    'prompt.json': '302d496e3ed8afcbd20d34b5c5de60a21293af03562fc31c49922e7b806fe11d3be30ff9dfa24feaf5ec1c2bb7190cdf',
    'expectedResults.json':
        'a2c724299b17a7cd55f4fd236095fce1c6d2552c9c866d774f8fea547c7afd16b72c2b0290a223946f14e38fe9c166a7',
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def write(document):
    return json.dumps(document, indent=2).encode()


def parse(name, raw):
    document = json.loads(raw)
    require(write(document) == raw, f'{name}: writing it again does not give it back')
    return document


def judged(group):
    return group['parameterSet'] == 'ML-DSA-87' and group.get('externalMu', False) is False


def extract(prompt, results):
    """The two files less the groups that are not judged, and the groups kept."""
    prompt, results = parse('prompt.json', prompt), parse('expectedResults.json', results)
    kept = [group['tgId'] for group in prompt['testGroups'] if judged(group)]
    require(kept, 'no group is judged')
    require([group['tgId'] for group in prompt['testGroups']]
            == [group['tgId'] for group in results['testGroups']], 'the two files hold other groups')
    for document in (prompt, results):
        document['testGroups'] = [group for group in document['testGroups'] if group['tgId'] in kept]
    return write(prompt), write(results), kept


def digest(name, data):
    with tempfile.TemporaryDirectory() as scratch:
        Path(scratch, name).write_bytes(data)
        done = subprocess.run(['openssl', 'dgst', '-sha384', '-r', name], cwd=scratch,
                              stdin=subprocess.DEVNULL, capture_output=True, check=True,
                              env={'PATH': os.environ['PATH'], 'HOME': scratch, 'TMPDIR': scratch,
                                   'OPENSSL_CONF': '/dev/null'})
    return done.stdout.split()[0].decode()


def identify(path):
    data = path.read_bytes()
    require(digest(path.name, data) == UPSTREAM[path.name], f'{path}: not the pinned upstream {path.name}')
    return data


def main(args):
    require(len(args) == 3, 'expected <prompt.json> <expectedResults.json> <new directory>')
    inputs = [Path(arg).absolute() for arg in args[:2]]
    require([path.name for path in inputs] == list(UPSTREAM), 'expected prompt.json, then expectedResults.json')
    prompt, results, kept = extract(*map(identify, inputs))
    out = Path(args[2])
    out.mkdir()
    for name, data in zip(UPSTREAM, (prompt, results)):
        (out / name).write_bytes(data)
        print(f'{name}: {len(data)} bytes, groups {kept}')


if __name__ == '__main__':
    try:
        main(sys.argv[1:])
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as error:
        sys.exit(f'extract_acvp: refused: {error}')
