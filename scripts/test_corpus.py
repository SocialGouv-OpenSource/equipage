"""Exercise the real reconciliation in isolated, synthetic scratch trees."""

import fcntl
import itertools
import os
from pathlib import Path
import random
import runpy
import subprocess
import tempfile
import unittest
from unittest.mock import patch


api = runpy.run_path(str(Path(__file__).with_name('corpus.py')))
live = api['publish'].__globals__
encode, read, write = (api[k] for k in ('encode', 'read', 'write'))
manifest, index, plan = (api[k] for k in ('MANIFEST', 'INDEX', 'PLAN'))
retired = 'payloads/org-a/old.json'
added = 'payloads/org-a/new.json'
kept = 'payloads/org-a/kept.json'


def fixture(payload):
    spec = {'payloads': {payload: {}, kept: {}}, 'envelopes': {}, 'variants': [], 'bundles': {}}
    files = {'build.json': payload.encode(), payload: b'{}', kept: b'[]'}
    files[manifest] = encode({'version': 1, 'files': {p: api['digest'](v) for p, v in files.items()}})
    return spec, files


def populate(root, files):
    root.mkdir()
    for path, data in files.items():
        write(root, path, data)


def transaction(wanted=added):
    target = Path(tempfile.mkdtemp())
    run = Path(tempfile.mkdtemp(prefix='corpus-', dir=target))
    root = target / 'live'
    old_plan, before = fixture(retired)
    new_plan, after = fixture(wanted)
    populate(run / 'before', before)
    populate(run / 'after', after)
    write(run, 'old.json', encode(old_plan))
    write(run, 'new.json', encode(new_plan))
    before[index] = api['indexed'](b'{"files":[]}', {}, before)
    write(run, 'old-index.json', before[index])
    after[index] = api['indexed'](b'{"files":[]}', {}, after)
    populate(root, {**before, plan: encode(new_plan), 'manual.json': b'manual'})
    write(run, 'delta.json', api['report'](root, before, after))
    return root, target, run, before, after


def interrupted(step, args, stop, before=False):
    """Run a step and cut it short at its move number `stop`, just after it
    or just before it."""
    moves = []
    def interrupt(src, dst, name):
        moves.append(name)
        if before and len(moves) == stop:
            raise KeyboardInterrupt()
        api['move'](src, dst, name)
        if len(moves) == stop:
            raise KeyboardInterrupt()
    with patch.dict(live, move=interrupt):
        try:
            api[step](*args)
        except KeyboardInterrupt:
            return moves
    return None


def repository():
    """A scratch git repository that reads no configuration of the machine."""
    repo = Path(tempfile.mkdtemp())
    env = {'PATH': os.environ['PATH'], 'HOME': str(repo), 'GIT_CONFIG_NOSYSTEM': '1'}
    def git(*args):
        subprocess.run(['git', '-c', 'user.name=test', '-c', 'user.email=test@example.org', *args],
                       cwd=repo, env=env, stdin=subprocess.DEVNULL, capture_output=True, check=True)
    def commit(files):
        for name, data in files.items():
            (repo / 'conformance' / name).unlink(missing_ok=True)
            write(repo / 'conformance', name, data)
            git('add', '--', f'conformance/{name}')
        git('commit', '-q', '-m', 'step')
    git('init', '-q', '-b', 'main')
    (repo / 'conformance/segments').mkdir(parents=True)
    return repo, commit, git


class Corpus(unittest.TestCase):
    def assert_tree(self, root, files):
        self.assertEqual(read(root, 'manual.json'), b'manual')
        self.assertEqual({str(p.relative_to(root)) for p, _ in api['walk'](root)},
                         {plan, 'manual.json', *files})
        for path, data in files.items():
            self.assertEqual(read(root, path), data)

    def test_inventory(self):
        spec, files = fixture(retired)
        for raw, error, message in [
            (None, FileNotFoundError, 'ownership.json'),
            (b'{"files":{},"files":{}}', ValueError, 'duplicate'),
            (b'{"files":{}}', ValueError, 'ownership differs'),
            (files[manifest].replace(b'"version":1', b'"version":true'), ValueError, 'noncanonical'),
            (files[manifest].replace(b'build.json', b'../manual.json'), ValueError, 'ownership differs'),
            (files[manifest].replace(api['digest'](b'{}').encode(), b'0' * 96), ValueError, 'edited'),
        ]:
            with self.subTest(message=message):
                root = Path(tempfile.mkdtemp()) / 'live'
                populate(root, {k: v for k, v in files.items() if k != manifest})
                write(root, plan, encode(spec))
                if raw is not None:
                    write(root, manifest, raw)
                with self.assertRaisesRegex(error, message):
                    api['inventory'](root, spec)

    def test_links_and_collisions(self):
        root, target, run, before, after = transaction()
        (root / 'sub').symlink_to(root / 'payloads')
        with self.assertRaisesRegex(ValueError, 'plain directory'):
            read(root, 'sub/org-a/old.json')
        (root / added).symlink_to('absent')
        with self.assertRaisesRegex(ValueError, 'unmanaged collision'):
            api['publish'](root, target, run, self.fail)
        os.link(root / retired, target / 'extra')
        with self.assertRaisesRegex(ValueError, 'single regular file'):
            read(root, retired)

    def test_stale(self):
        root, target, run, before, after = transaction()
        with (root / retired).open('r+b') as handle:
            handle.write(b'[]')
        with self.assertRaisesRegex(ValueError, 'changed since staging'):
            api['publish'](root, target, run, self.fail)
        self.assertFalse((target / api['ACTIVE']).exists())

    def test_shrink(self):
        root, target, run, before, after = transaction()
        api['publish'](root, target, run, lambda: self.assert_tree(root, after))
        self.assert_tree(root, after)
        self.assertEqual(read(run / 'backup', retired), before[retired])
        self.assertEqual(api['delta'](after, after), {})
        self.assertFalse((target / api['ACTIVE']).exists())

    def test_the_budget_counts_every_file_and_admits_its_last_byte(self):
        root, target, run, before, after = transaction()
        used = api['parse'](read(run, 'delta.json'))['bytes']
        filler = root / 'filler'
        filler.touch()
        os.truncate(filler, 12_000_000 - used)
        self.assertEqual(api['parse'](api['report'](root, before, after))['bytes'], 12_000_000)
        os.truncate(filler, 12_000_001 - used)
        with self.assertRaisesRegex(ValueError, 'exceeds corpus budget: 12000001'):
            api['report'](root, before, after)

    def test_verification_failure(self):
        root, target, run, before, after = transaction()
        def refuse():
            raise ValueError('verification failed')
        with self.assertRaisesRegex(ValueError, 'verification failed'):
            api['publish'](root, target, run, refuse)
        self.assert_tree(root, before)
        self.assertFalse((target / api['ACTIVE']).exists())

    def test_late_collision_is_not_rolled_back_as_our_file(self):
        for path in (added, 'build.json', index, manifest):
            with self.subTest(path=path):
                root, target, run, before, after = transaction()
                def collide(src, dst, name):
                    if src == run / 'pending' and name == path:
                        write(root, path, after[path])
                    api['move'](src, dst, name)
                with patch.dict(api['publish'].__globals__, move=collide):
                    with self.assertRaises((ValueError, FileExistsError)):
                        api['publish'](root, target, run, self.fail)
                self.assertEqual(api['current'](root, path), after[path])
                self.assertTrue((target / api['ACTIVE']).exists())
                (root / path).rename(target / 'external')
                api['recover'](root, target)
                self.assert_tree(root, before)

    def test_retired_inputs_are_not_sources_for_the_next_run(self):
        root, _, _, before, after = transaction()
        for section, field in [('envelopes', 'payload'), ('bundles', 'root'), ('builds', 'root')]:
            spec = api['parse'](read(root, plan))
            spec[section] = {'sample': {field: retired}}
            (root / plan).write_bytes(encode(spec))
            with self.subTest(section=section), self.assertRaisesRegex(ValueError, 'retired input'):
                api['report'](root, before, after)
            spec[section]['sample'][field] = added
            (root / plan).write_bytes(encode(spec))
            api['report'](root, before, after)

    def test_interruption(self):
        # Only the marker and the data moves: the final rename commits the transaction.
        for stop in range(1, 10):
            with self.subTest(stop=stop):
                root, target, run, before, after = transaction()
                moves = interrupted('publish', (root, target, run, lambda: None), stop)
                self.assertEqual(len(moves), stop)
                if stop == 9:
                    self.assertEqual(moves[-4:], [index, index, manifest, manifest])
                api['recover'](root, target)
                self.assert_tree(root, before)
                self.assertFalse((target / api['ACTIVE']).exists())

    def test_an_interrupted_recovery_resumes(self):
        for stop, early in itertools.product(range(1, 10), (False, True)):
            for again in itertools.count(1):
                root, target, run, before, after = transaction()
                interrupted('publish', (root, target, run, lambda: None), stop)
                cut = interrupted('recover', (root, target), again, early)
                with self.subTest(stop=stop, again=again, early=early):
                    if (target / api['ACTIVE']).exists():
                        api['recover'](root, target)
                    self.assert_tree(root, before)
                if cut is None:
                    break
        self.assertEqual(again, 10, 'a full rollback makes nine moves, each of them cut above')

    def test_recovery_after_the_old_files_were_put_back(self):
        # What `git checkout -- conformance` does: the new names stay.
        for stop in range(1, 10):
            with self.subTest(stop=stop):
                root, target, run, before, after = transaction()
                interrupted('publish', (root, target, run, lambda: None), stop)
                for name, data in before.items():
                    (root / name).unlink(missing_ok=True)
                    write(root, name, data)
                api['recover'](root, target)
                self.assert_tree(root, before)
                self.assertFalse((target / api['ACTIVE']).exists())

    def test_recovery_names_a_foreign_file_and_finishes_once_it_is_out(self):
        for stop in range(1, 10):
            for name in (retired, added, 'build.json', index, manifest):
                with self.subTest(stop=stop, name=name):
                    root, target, run, before, after = transaction()
                    interrupted('publish', (root, target, run, lambda: None), stop)
                    (root / name).unlink(missing_ok=True)
                    write(root, name, b'foreign')
                    with self.assertRaisesRegex(ValueError, f'move {name} outside the tree'):
                        api['recover'](root, target)
                    self.assertEqual(read(root, name), b'foreign')
                    self.assertTrue((target / api['ACTIVE']).exists())
                    (root / name).rename(target / 'foreign')
                    api['recover'](root, target)
                    self.assert_tree(root, before)

    def test_recovery_leaves_an_unchanged_file_to_its_editor(self):
        root, target, run, before, after = transaction()
        interrupted('publish', (root, target, run, lambda: None), 5)
        (root / kept).write_bytes(b'edited')
        api['recover'](root, target)
        self.assert_tree(root, {**before, kept: b'edited'})

    def test_the_old_plan_is_the_newest_committed_one_that_made_the_outputs(self):
        old_plan, before = fixture(retired)
        new_plan, after = fixture(added)
        old_plan, new_plan = encode(old_plan), encode(new_plan)
        outputs = {k: v for k, v in after.items() if k != kept}
        def expect(repo, answer):
            with patch.dict(live, REPO=repo):
                self.assertEqual(api['baseline'](repo / 'conformance'), answer)
        repo, commit, git = repository()
        commit({**before, plan: old_plan})
        expect(repo, (old_plan, True))
        commit({plan: new_plan})
        expect(repo, (old_plan, True))
        for name, data in outputs.items():
            (repo / 'conformance' / name).unlink(missing_ok=True)
            write(repo / 'conformance', name, data)
        expect(repo, (new_plan, False))
        commit(outputs)
        expect(repo, (new_plan, True))
        commit({plan: old_plan})
        (repo / 'conformance' / kept).write_bytes(b'edited')
        with self.assertRaisesRegex(ValueError, f'ownership differs.*; .*edited generated file: {kept}') as refused:
            expect(repo, None)
        self.assertEqual(str(refused.exception).count('; '), 1, 'only the plans committed with this inventory')
        repo, commit, git = repository()
        commit({**before, plan: old_plan})
        commit(outputs)
        commit({plan: new_plan})
        expect(repo, (new_plan, True))

    def test_any_committed_plan_of_the_live_outputs_is_found(self):
        """Random histories against a model of the plans a commit can reach.
        A revert is an old version committed again; a merge may keep one side
        whole. The model also knows what three weaker searches would miss, and
        the test keeps cases of each kind."""
        draw = random.Random(145)
        versions = []
        for name in ('one', 'two', 'three'):
            spec, files = fixture(f'payloads/org-a/{name}.json')
            versions.append((encode(spec), files))
        repo, commit, git = repository()
        stream, count = [], itertools.count(1)
        def mark(kind, *lines):
            number = next(count)
            stream.append(b'\n'.join([kind, b'mark :%d' % number, *lines, b'']))
            return number
        def blob(data):
            return mark(b'blob', b'data %d' % len(data), data)
        plans = [blob(data) for data, _ in versions]
        outputs = [{name: blob(data) for name, data in files.items()} for _, files in versions]
        kinds = {kind: [] for kind in ('refused', 'other inventory', 'other parent', 'pruned side', 'plain')}
        for seed in range(600):
            history = []
            for step in range(draw.randint(3, 9)):
                parents = draw.sample(history[-4:], min(len(history), draw.choice([1, 2])))
                states = [parent['state'] for parent in parents] or [(0, 0)]
                held, made = states[0]
                state = held, made = draw.choice([*states, (held, draw.randrange(3)), (draw.randrange(3), made)])
                def reach(field, sources, own={held}):
                    return own.union(*(source[field] for source in sources))
                same = [parent for parent in parents if parent['state'] == state]
                node = {'state': state, 'all': reach('all', parents), 'first': reach('first', parents[:1]),
                        'pruned': reach('pruned', same[:1] or parents),
                        'pairs': reach('pairs', parents, {state})}
                tree = {plan: plans[held], **outputs[made]}
                node['mark'] = mark(
                    b'commit refs/heads/h%d' % seed, b'committer test <test@example.org> %d +0000' % next(count),
                    b'data 4', b'step',
                    *(b'%s :%d' % (b'merge' if n else b'from', parent['mark']) for n, parent in enumerate(parents)),
                    b'deleteall', *(b'M 100644 :%d conformance/%s' % (b, n.encode()) for n, b in tree.items()))
                history.append(node)
                kinds['refused' if made not in node['all'] else
                      'pruned side' if made not in node['pruned'] else
                      'other parent' if made not in node['first'] else
                      'other inventory' if (made, made) not in node['pairs'] else 'plain'].append(node)
        subprocess.run(['git', 'fast-import', '--quiet', '--force', '--export-marks=marks'], cwd=repo,
                       input=b''.join(stream), check=True,
                       env={'PATH': os.environ['PATH'], 'HOME': str(repo), 'GIT_CONFIG_NOSYSTEM': '1'})
        named = dict(line.split() for line in (repo / 'marks').read_text().splitlines())
        for kind, nodes in kinds.items():
            self.assertGreaterEqual(len(nodes), 8, kind)
            for node in draw.sample(nodes, 8):
                _, made = node['state']
                for name in {name for _, files in versions for name in files}:
                    (repo / 'conformance' / name).unlink(missing_ok=True)
                for name, data in versions[made][1].items():
                    write(repo / 'conformance', name, data)
                git('update-ref', '--no-deref', 'HEAD', named[f':{node["mark"]}'])
                with self.subTest(kind=kind, commit=node['mark']), patch.dict(live, REPO=repo):
                    if kind == 'refused':
                        with self.assertRaisesRegex(ValueError, 'no committed plan describes'):
                            api['baseline'](repo / 'conformance')
                    else:
                        self.assertEqual(api['baseline'](repo / 'conformance'), (versions[made][0], True))

    def test_an_unreadable_old_plan_does_not_end_the_search(self):
        old_plan, before = fixture(retired)
        old_plan = encode(old_plan)
        for unreadable in (b'{"payloads":{},"envelopes":[],"variants":[],"bundles":{}}', b'[]', b'not JSON', None):
            with self.subTest(unreadable=unreadable):
                repo, commit, git = repository()
                commit({**before, plan: old_plan})
                if unreadable is None:
                    git('rm', '-q', f'conformance/{plan}')
                    git('commit', '-q', '-m', 'step')
                else:
                    commit({plan: unreadable})
                with patch.dict(live, REPO=repo):
                    self.assertEqual(api['baseline'](repo / 'conformance'), (old_plan, True))

    def test_the_search_reads_no_signature_output(self):
        # `git log` prints what gpg says of a signed commit on standard output when asked to.
        old_plan, before = fixture(retired)
        repo, commit, git = repository()
        commit({**before, plan: encode(old_plan)})
        git('config', 'log.showSignature', 'true')
        git('config', 'gpg.program', str(repo / 'gpg'))
        (repo / 'gpg').write_text('#!/bin/sh\ncat >/dev/null\necho "[GNUPG:] SIG_CREATED " >&2\n'
                                  'echo "-----BEGIN PGP SIGNATURE-----"\necho "-----END PGP SIGNATURE-----"\n')
        (repo / 'gpg').chmod(0o755)
        git('commit', '-q', '-S', '--amend', '--no-edit')
        shown = subprocess.run(['git', 'log', '--format=%H'], cwd=repo, capture_output=True, text=True,
                               env={'PATH': os.environ['PATH'], 'HOME': str(repo), 'GIT_CONFIG_NOSYSTEM': '1'})
        self.assertGreater(len(shown.stdout.split()), 1, 'the setting has no effect: this test proves nothing')
        with patch.dict(live, REPO=repo):
            self.assertEqual(api['baseline'](repo / 'conformance'), (encode(old_plan), True))

    def reconciled(self, *args, committed=True, reviewed=None, changes=b'{"a":1}'):
        """Run `main` on a run staged beforehand, everything but it stubbed."""
        repo = Path(tempfile.mkdtemp())
        (repo / 'conformance').mkdir()
        write(repo / 'conformance', plan, b'{}')
        def staged(name, **files):
            run = repo / 'target' / name
            run.mkdir(parents=True, exist_ok=True)
            held = {'delta': b'{"changes":' + changes + b'}', 'old': b'{}', 'new': b'{}', 'index': b'{}', **files}
            for part, data in held.items():
                (run / f'{part}.json').write_bytes(data)
            return run
        calls = []
        stubs = {'REPO': repo, 'judge': calls.append, 'baseline': lambda _: (b'{}', committed),
                 'inventory': lambda *_: calls.append('inventory'),
                 'generate': lambda *_: staged('corpus-again000'),
                 'publish': lambda root, target, run, verify: (calls.append(run.name), verify())}
        staged('corpus-reviewed', **(reviewed or {}))
        with patch.dict(live, stubs):
            api['main'](list(args))
        return calls

    def test_only_the_applied_tree_is_linted(self):
        self.assertEqual(self.reconciled('stage'), [])
        self.assertEqual(self.reconciled('apply', 'corpus-reviewed'),
                         ['corpus-again000', 'inventory', 'check', 'crypto'])

    def test_only_the_reviewed_result_is_applied(self):
        # Committing the plan in between changes where the old one is read, not the result.
        self.assertIn('crypto', self.reconciled('apply', 'corpus-reviewed', reviewed={'old': b'{"other":1}'}))
        for part in ('delta', 'new', 'index'):
            with self.subTest(part=part), self.assertRaisesRegex(ValueError, f'review: {part}.json changed'):
                self.reconciled('apply', 'corpus-reviewed', reviewed={part: b'{"changes":{}}'})

    def test_changes_need_a_committed_inventory(self):
        with self.assertRaisesRegex(ValueError, 'committed at HEAD'):
            self.reconciled('stage', committed=False)
        self.assertEqual(self.reconciled('stage', committed=False, changes=b'{}'), [])

    def test_nothing_runs_over_an_unfinished_application(self):
        repo = Path(tempfile.mkdtemp())
        (repo / 'conformance').mkdir()
        (repo / 'target').mkdir()
        write(repo / 'target', api['ACTIVE'], b'corpus-abcdefgh')
        with patch.dict(live, REPO=repo):
            for args in (['check'], ['stage'], ['apply', 'corpus-abcdefgh']):
                with self.subTest(args=args), self.assertRaisesRegex(ValueError, 'unfinished reconciliation'):
                    api['main'](args)

    def test_an_empty_application_is_judged_too(self):
        root, target, run, before, after = transaction(retired)
        with self.assertRaisesRegex(ValueError, 'judged'):
            def verify():
                raise ValueError('judged')
            api['publish'](root, target, run, verify)
        self.assert_tree(root, before)
        self.assertFalse((target / api['ACTIVE']).exists())

    def test_a_plan_edited_after_staging_is_refused(self):
        root, target, run, before, after = transaction()
        with (root / plan).open('ab') as handle:
            handle.write(b' ')
        with self.assertRaisesRegex(ValueError, 'plan changed since staging'):
            api['publish'](root, target, run, self.fail)

    def test_an_edit_during_the_application_stops_it(self):
        root, target, run, before, after = transaction()
        def edit(src, dst, name):
            api['move'](src, dst, name)
            if name == api['ACTIVE'] and dst == target:
                (root / retired).write_bytes(b'edited')
        with patch.dict(live, move=edit), self.assertRaisesRegex(ValueError, f'move {retired} outside'):
            api['publish'](root, target, run, self.fail)
        self.assertEqual(read(root, retired), b'edited')

    def test_a_generated_directory_holds_only_owned_segments(self):
        spec, files = fixture(retired)
        root = Path(tempfile.mkdtemp()) / 'live'
        populate(root, {**files, 'segments/manual/witness.b64u': b'YQ'})
        self.assertEqual(api['inventory'](root, spec), files)
        for role in api['ROLES']:
            write(root, f'segments/{role}/stray.b64u', b'YQ')
            with self.subTest(role=role), self.assertRaisesRegex(ValueError, 'unowned segment'):
                api['inventory'](root, spec)
            (root / f'segments/{role}/stray.b64u').rename(root.parent / role)

    def test_checks_run_together_and_never_beside_a_writer(self):
        repo = Path(tempfile.mkdtemp())
        (repo / 'conformance').mkdir()
        write(repo / 'conformance', plan, b'{}')
        held = os.open(repo / 'conformance', os.O_DIRECTORY)
        self.addCleanup(os.close, held)
        with patch.dict(live, REPO=repo, inventory=lambda *_: None):
            fcntl.flock(held, fcntl.LOCK_SH | fcntl.LOCK_NB)
            api['main'](['check'])
            with self.assertRaises(BlockingIOError):
                api['main'](['stage'])
            fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
            with self.assertRaises(BlockingIOError):
                api['main'](['check'])

    def test_a_planned_bundle_may_nest_a_hand_written_recipe(self):
        spec, files = fixture(retired)
        fields = ('delegation', 'profile', 'snapshot')
        spec['bundles'] = {'org-a/b': {'root': retired, **{f: 'org-a/manual' for f in fields}}}
        for here, other in [('', '-reversed'), ('-reversed', '')]:
            files[f'recipes/org-a/b{here}.json'] = encode(
                {'permutation_of': f'org-a/b{other}', 'fill': {f: {'recipe': f'org-a/manual{here}'} for f in fields}})
        def judge(files):
            del files[manifest]
            files[manifest] = encode({'version': 1, 'files': {p: api['digest'](v) for p, v in files.items()}})
            root = Path(tempfile.mkdtemp()) / 'live'
            populate(root, files)
            (root / 'segments').mkdir()
            return api['inventory'](root, spec)
        self.assertEqual(judge(files), files)
        files['recipes/org-a/b.json'] = files['recipes/org-a/b.json'].replace(b'org-a/manual', b'org-a/other')
        with self.assertRaisesRegex(ValueError, 'wrong nested recipe'):
            judge(files)

    def test_one_dgst_hashes_an_inventory_with_its_input_closed(self):
        spec, files = fixture(retired)
        root = Path(tempfile.mkdtemp()) / 'live'
        populate(root, files)
        (root / 'segments').mkdir()
        with patch.dict(live['HASHED'], clear=True), \
                patch.object(subprocess, 'run', wraps=subprocess.run) as run:
            api['inventory'](root, spec)
            api['inventory'](root, spec)
        call, = run.call_args_list
        self.assertEqual(call.args[0][:4], ['openssl', 'dgst', '-sha384', '-r'])
        self.assertEqual(call.kwargs['stdin'], subprocess.DEVNULL)
        self.assertEqual(set(call.kwargs['env']), {'HOME', 'TMPDIR', 'OPENSSL_CONF', 'PATH'})


if __name__ == '__main__':
    unittest.main()
