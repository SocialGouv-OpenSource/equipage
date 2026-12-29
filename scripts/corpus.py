"""Stage, review and reconcile generated files. No manifest supplies a move path."""

import contextlib
import ctypes
import fcntl
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile


REPO = Path(__file__).absolute().parents[1]
MANIFEST = 'gen/ownership.json'
PLAN = 'gen/plan.json'
INDEX = 'index.json'
ACTIVE = 'corpus-active'
BUDGET = 12_000_000  # bytes under conformance/ (record 0007, section 6, rule 9)
ROLES = ('protected', 'signature')
NAME = r'[A-Za-z0-9_][A-Za-z0-9_.-]*'
HEX = r'[0-9a-f]{96}'
HASHED = {}
REFUSALS = (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.CalledProcessError)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def distinct(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs), 'duplicate JSON member')
    return result


def parse(data):
    return json.loads(data, object_pairs_hook=distinct)


def encode(value):
    return (json.dumps(value, sort_keys=True, separators=(',', ':')) + '\n').encode()


def digests(values):
    """One `dgst` over the files not hashed yet in this run, as record 0007,
    section 4, rules 6 and 7 ask: standard input closed, a scratch home and
    an empty configuration."""
    missing = list(dict.fromkeys(value for value in values if value not in HASHED))
    if not missing:
        return
    with tempfile.TemporaryDirectory() as scratch:
        names = [str(n) for n in range(len(missing))]
        for name, value in zip(names, missing):
            Path(scratch, name).write_bytes(value)
        done = subprocess.run(['openssl', 'dgst', '-sha384', '-r', *names], cwd=scratch,
                              stdin=subprocess.DEVNULL, capture_output=True, check=True,
                              env={'HOME': scratch, 'TMPDIR': scratch, 'OPENSSL_CONF': '/dev/null',
                                   'PATH': os.environ['PATH']})
    rows = [row.split(' ', 1)[0] for row in done.stdout.decode('ascii').splitlines()]
    require(not done.stderr and len(rows) == len(missing)
            and all(re.fullmatch(HEX, row) for row in rows), 'unexpected openssl dgst result')
    HASHED.update(zip(missing, rows))


def digest(data):
    digests([data])
    return HASHED[data]


def directory(path):
    require(stat.S_ISDIR(path.lstat().st_mode), f'not a plain directory: {path}')
    return path


def locate(root, name, create=False):
    require(all(re.fullmatch(NAME, part) for part in name.split('/')), f'invalid path: {name}')
    path = directory(root)
    for component in name.split('/')[:-1]:
        path /= component
        if create:
            path.mkdir(exist_ok=True)
        directory(path)
    return path / name.split('/')[-1]


def size(path):
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1, f'not a single regular file: {path}')
    return info.st_size


def read(root, name):
    path = locate(root, name)
    size(path)
    return path.read_bytes()


def write(root, name, data):
    with locate(root, name, create=True).open('xb') as handle:
        handle.write(data)


def walk(root):
    # Count each path even if a read-only foreign corpus has other links.
    # Every file we read or move separately requires a single link.
    for child in directory(root).iterdir():
        info = child.lstat()
        if stat.S_ISDIR(info.st_mode):
            yield from walk(child)
        else:
            require(stat.S_ISREG(info.st_mode), f'not a regular file: {child}')
            yield child, info.st_size


def planned(plan):
    payloads = set(plan['payloads'])
    for path in payloads:
        require(re.fullmatch(r'payloads/(?!golden/|fixtures/|controls/|applied/)' + NAME
                             + '/' + NAME + r'\.json', path), f'invalid generated payload: {path}')
    recipes = {}
    envelopes = plan['envelopes']
    variants = [(v['envelope'] + '-' + v['name'], envelopes[v['envelope']]) for v in plan['variants']]
    for name, spec in [*envelopes.items(), *variants, *plan['bundles'].items()]:
        require(re.fullmatch(NAME + '(/' + NAME + ')*', name), f'invalid recipe: {name}')
        for suffix, other in [('', '-reversed'), ('-reversed', '')]:
            path = f'recipes/{name}{suffix}.json'
            require(path not in recipes, f'duplicate planned recipe: {path}')
            recipes[path] = (name + other, suffix, spec)
    return payloads, recipes


def inventory(root, plan, exclusive=False):
    raw = read(root, MANIFEST)
    declared = parse(raw)['files']
    payloads, recipes = planned(plan)
    expected = {'build.json', *payloads, *recipes}
    data = {name: read(root, name) for name in sorted(expected)}
    for path, (other, suffix, spec) in recipes.items():
        recipe = parse(data[path])
        require(recipe['permutation_of'] == other, f'wrong sibling: {path}')
        fill = recipe['fill']
        if 'payload' in spec:
            require(fill['payload'] == {'clear': spec['payload']} and fill['signatures'],
                    f'wrong payload or empty signatures: {path}')
            for entry in fill['signatures']:
                for role in ROLES:
                    name = entry[role]['segment']
                    require(re.fullmatch(f'segments/{role}/{HEX}\\.b64u', name),
                            f'wrong segment role or address: {name}')
                    expected.add(name)
        else:
            for field in ('delegation', 'profile', 'snapshot'):
                target = spec[field] + suffix
                # The nested recipe may be hand-written: the lint finds a missing one.
                require(fill[field] == {'recipe': target}, f'wrong nested recipe: {path}')
    require(set(declared) == expected, 'ownership differs from the planned files and references')
    for name in sorted(expected - data.keys()):
        data[name] = read(root, name)
    digests(data.values())
    for name, value in data.items():
        actual = digest(value)
        require(declared[name] == actual, f'edited generated file: {name}')
        if name.startswith('segments/'):
            require(Path(name).stem == actual, f'wrong segment digest: {name}')
    require(raw == encode({'files': declared, 'version': 1}), 'noncanonical ownership manifest')
    data[MANIFEST] = raw
    if exclusive:
        require({str(p.relative_to(root)) for p, _ in walk(root)} == data.keys(),
                'unplanned candidate file')
    elif os.path.lexists(root / 'segments'):
        for role in ROLES:
            folder = locate(root, f'segments/{role}')
            if os.path.lexists(folder):
                for p, _ in walk(folder):
                    require(str(p.relative_to(root)) in data, f'unowned segment: {p}')
    return data


def indexed(index, before, after):
    """Preserve every unmanaged row of the index, including test keys."""
    rows = parse(index)['files']
    entries = {row['path']: row for row in rows}
    require(len(entries) == len(rows), 'duplicate index path')
    digests([*before.values(), *after.values()])
    for path, value in before.items():
        if path != MANIFEST:
            require(entries.pop(path) == {'path': path, 'sha384': digest(value), 'len': len(value)},
                    f'wrong old index entry: {path}')
    for path, value in after.items():
        if path != MANIFEST:
            require(path not in entries, f'unmanaged index collision: {path}')
            entries[path] = {'path': path, 'sha384': digest(value), 'len': len(value)}
    lines = ['    { "path": "%(path)s", "sha384": "%(sha384)s", "len": %(len)d }' % entries[p]
             for p in sorted(entries)]
    return ('{\n  "index_format": 1,\n  "files": [\n' + ',\n'.join(lines) + '\n  ]\n}\n').encode()


def delta(before, after):
    return {p: [digest(before[p]) if p in before else None, digest(after[p]) if p in after else None]
            for p in sorted(before.keys() | after.keys()) if before.get(p) != after.get(p)}


def report(root, before, after):
    plan = parse(read(root, PLAN))
    retired = before.keys() - after.keys()
    for section, field in [('envelopes', 'payload'), ('bundles', 'root'), ('builds', 'root')]:
        for spec in plan.get(section, {}).values():
            require(spec[field] not in retired, f'retired input: {spec[field]}')
    for name in after.keys() - before.keys():
        try:
            locate(root, name).lstat()
        except FileNotFoundError:
            continue
        raise ValueError(f'unmanaged collision: {name}')
    total = sum(n for _, n in walk(root)) - sum(map(len, before.values())) + sum(map(len, after.values()))
    require(total <= BUDGET, f'candidate exceeds corpus budget: {total}')
    return encode({'bytes': total, 'changes': delta(before, after)})


def move(src, dst, name):
    """Linux renameat2(RENAME_NOREPLACE): a late destination never gets overwritten."""
    source = locate(src, name)
    size(source)
    destination = locate(dst, name, create=True)
    rename = ctypes.CDLL(None, use_errno=True).renameat2
    if rename(-100, os.fsencode(source), -100, os.fsencode(destination), 1):
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error), str(destination))


def current(root, name):
    try:
        return read(root, name)
    except FileNotFoundError:
        return None


def snapshots(run):
    old = inventory(directory(run / 'before'), parse(read(run, 'old.json')), exclusive=True)
    new = inventory(directory(run / 'after'), parse(read(run, 'new.json')), exclusive=True)
    index = read(run, 'old-index.json')
    new[INDEX] = indexed(index, old, new)
    old[INDEX] = index
    require(delta(old, new) == parse(read(run, 'delta.json'))['changes'], 'delta changed')
    return old, new


def ordered(before, after):
    names = {p for p in before.keys() | after.keys() if before.get(p) != after.get(p)}
    return sorted(names, key=lambda p: (p == MANIFEST, p == INDEX, p))


def finish(target, run, outcome):
    move(target, directory(run / outcome), ACTIVE)


def recover(root, target):
    """Bring every changed name back to its verified snapshot, whoever moved
    it since. Each attempt works in a directory of its own, so an interrupted
    one leaves nothing in the way of the next."""
    run = run_directory(target, read(target, ACTIVE).decode())
    old, new = snapshots(run)
    attempt = Path(tempfile.mkdtemp(prefix='recover-', dir=run))
    for folder in ('rejected', 'restored'):
        (attempt / folder).mkdir()
    for name in reversed(ordered(old, new)):
        held = current(root, name)
        if held == old.get(name):
            continue
        require(held in (None, new.get(name)),
                f'cannot safely roll back: move {name} outside the tree, then recover again')
        if held is not None:
            # A failed no-replace rename leaves our candidate in pending.
            require(current(directory(run / 'pending'), name) is None,
                    f'unpublished candidate: move {name} outside the tree, then recover again')
            move(root, attempt / 'rejected', name)
        if name in old:
            write(attempt / 'restored', name, old[name])
            move(attempt / 'restored', root, name)
    for name in ordered(old, new):
        require(current(root, name) == old.get(name), f'rollback mismatch: {name}')
    finish(target, run, 'rolled-back')


def publish(root, target, run, verify):
    old, new = snapshots(run)
    require(read(root, PLAN) == read(run, 'new.json'), 'plan changed since staging')
    for name, value in old.items():
        require(read(root, name) == value, f'old file changed since staging: {name}')
    require(report(root, old, new) == read(run, 'delta.json'), 'reviewed report changed')
    if old == new:
        verify()
        print('corpus: no changes')
        return
    for folder in ('backup', 'pending', 'rolled-back', 'completed'):
        (run / folder).mkdir()
    for name in ordered(old, new):
        if name in new:
            write(run / 'pending', name, new[name])
    write(run, ACTIVE, run.name.encode())
    move(run, target, ACTIVE)
    try:
        for name in ordered(old, new):
            if name in old:
                require(read(root, name) == old[name], f'concurrent edit: {name}')
                move(root, run / 'backup', name)
            if name in new:
                move(run / 'pending', root, name)
        verify()
        finish(target, run, 'completed')
    except Exception:
        recover(root, target)
        raise


def run_directory(target, name):
    require(re.fullmatch('corpus-[a-z0-9_]{8}', name), 'expected RUN=corpus-… from staging')
    return directory(target / name)


def baseline(root):
    """A plan whose outputs are the live ones, and whether their inventory is
    committed: only a committed inventory may retire names. Plans and outputs
    are committed in any order, reverted and merged, so every version of the
    plan that HEAD can reach is tried, and the inventory alone decides."""
    def git(*args):
        return subprocess.check_output(['git', *args], cwd=REPO, stdin=subprocess.DEVNULL)
    live = read(root, MANIFEST)
    manifest, plan = 'conformance/' + MANIFEST, 'conformance/' + PLAN
    def holds(commit):
        return git('ls-tree', commit, '--', manifest) and git('show', f'{commit}:{manifest}') == live
    if not holds('HEAD'):
        return read(root, PLAN), False
    refusals = []
    for commit in git('rev-list', '--full-history', 'HEAD', '--', manifest, plan).decode().split():
        try:
            old_plan = git('show', f'{commit}:{plan}')
            inventory(root, parse(old_plan))
            return old_plan, True
        except REFUSALS as error:
            # A plan committed with another inventory has nothing to explain here.
            if holds(commit):
                refusals.append(f'{commit[:12]}: {error}')
    raise ValueError('no committed plan describes the generated files: ' + '; '.join(refusals))


def generate(root, target, old_plan):
    old = inventory(root, parse(old_plan))
    plan = read(root, PLAN)
    planned(parse(plan))
    run = Path(tempfile.mkdtemp(prefix='corpus-', dir=target))
    scratch = locate(target, 'corpus-generator/scratch/' + run.name, create=True)
    require(not os.path.lexists(scratch), 'sandbox run already exists')
    subprocess.run(['cargo', 'run', '-q', '-p', 'xtask', '--', 'sandbox', '--root',
                    'target/corpus-generator', '--', 'python3', '-I',
                    str(root / 'gen/generate.py'), '--root', str(root), '--out',
                    str(scratch / 'candidate')], cwd=REPO, check=True)
    candidate = directory(scratch) / 'candidate'
    new = inventory(candidate, parse(plan), exclusive=True)
    for folder, files in [('before', old), ('after', new)]:
        (run / folder).mkdir()
        for name, value in files.items():
            write(run / folder, name, value)
    write(run, 'old.json', old_plan)
    write(run, 'new.json', plan)
    index = read(root, INDEX)
    write(run, 'old-index.json', index)
    new[INDEX] = indexed(index, old, new)
    old[INDEX] = index
    write(run, 'index.json', new[INDEX])
    write(run, 'delta.json', report(root, old, new))
    print(f'corpus: review target/{run.name}/delta.json and after/; RUN={run.name}')
    return run


def judge(command):
    subprocess.run(['cargo', 'run', '-q', '-p', 'equipage-conformance', '--', command],
                   cwd=REPO, check=True)


@contextlib.contextmanager
def locked(root, mode):
    handle = os.open(root, os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        fcntl.flock(handle, mode | fcntl.LOCK_NB)
        yield
    finally:
        os.close(handle)


def main(args):
    require(args in (['check'], ['stage'], ['recover']) or len(args) == 2 and args[0] == 'apply',
            'expected check, stage, apply RUN or recover')
    root = directory(REPO / 'conformance')
    (REPO / 'target').mkdir(exist_ok=True)
    target = directory(REPO / 'target')
    version = subprocess.check_output(['openssl', 'version'], stdin=subprocess.DEVNULL)
    require(version.startswith(b'OpenSSL 3.5.'), 'expected OpenSSL 3.5')
    # Checks may run together, never beside a writer.
    with locked(root, fcntl.LOCK_SH if args == ['check'] else fcntl.LOCK_EX):
        if args == ['recover']:
            recover(root, target)
            return
        require(not os.path.lexists(target / ACTIVE), 'unfinished reconciliation: run conformance:recover')
        if args == ['check']:
            inventory(root, parse(read(root, PLAN)))
            return
        reconcile(root, target, args[1:])


def reconcile(root, target, reviewed):
    """Stage a run; apply it when it reproduces the reviewed one."""
    # The old tree is not linted: hand-written files may already hold the
    # values of the new outputs. The tree applied is, before it is kept.
    old_plan, committed = baseline(root)
    run = generate(root, target, old_plan)
    require(committed or not parse(read(run, 'delta.json'))['changes'],
            'a nonempty delta needs the ownership manifest committed at HEAD')
    if not reviewed:
        return
    held = run_directory(target, reviewed[0])
    # The delta binds the bytes replaced, whichever commit their plan is read from.
    for name in ('delta.json', 'new.json', 'index.json'):
        require(read(held, name) == read(run, name), f'regenerate and review: {name} changed')
    def verify():
        inventory(root, parse(read(root, PLAN)))
        judge('check')
        judge('crypto')
    publish(root, target, run, verify)


if __name__ == '__main__':
    try:
        main(sys.argv[1:])
    except REFUSALS as error:
        sys.exit(f'corpus: refused: {error}')
