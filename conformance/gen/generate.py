"""The generator of the signed fixtures of lot 1 (decision record 0007,
sections 2 and 4; record 0002, rule 9.1).

It reads `gen/plan.json` and the test keys of `keys/test/`, and writes into
a fresh output directory, never into the tree it reads:

- each planned payload under `payloads/`, its keys expanded from the
  manifest;
- for each planned envelope, its clear payload reference, and for each signer and
  each half of its pair a header literal, a protected segment and a
  signature segment, signed by the pinned `openssl` over
  `ASCII(protected) || 0x2E || ASCII(payload)` (record 0002, rule 1.9):
  ML-DSA-87 in pure mode with the empty context, ES384 written as R then
  S in 96 bytes (rule 1.10), both deterministic;
- the recipe of each envelope and of each bundle, with its sibling in the
  other order (lint rule 7), and `build.json`;
- for each planned variant, an invalid half of an envelope: its entry signed
  over the signing input with one byte of the payload or of the protected
  segment flipped (`input-byte-flipped`), its signature with one byte
  flipped (`signature-byte-flipped`), or ML-DSA-87 signed under a non-empty
  context (`context-string`), written as a segment of its own and as a copy
  of the envelope's recipe, with its sibling, that declares the entry
  `fails`. A variant of another length than the algorithm's is refused: it
  is a case of `not-judged`;
- for the variant `second-signature`, the other valid ES384 signature of an
  entry: R kept and S replaced by n - S, n the order of P-384, which verifies
  over the same input. It is written as an entry of its own, after the one it
  is made from, in a copy of the envelope's recipe that declares both
  `verifies`: two entries share one `kid` (record 0002, rule 2.4, step c).

It shares no code with Equipage's signer: it is a script, and only the
`openssl` command line signs and hashes. It never verifies and never
decides: the lint and `conformance:crypto` judge what it writes.

Run it in the sandbox, with `-I`, through `task conformance:generate`:

    python3 -I conformance/gen/generate.py --root conformance --out <new directory>

Every subprocess starts with fixed arguments, no shell, standard input
closed, and an environment that holds only a scratch home, a scratch
temporary directory and an empty OpenSSL configuration (record 0007,
section 4, rule 6). No key is printed: a key is passed to `openssl` by
its path.
"""

import argparse
import base64
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

ALGS = ("ML-DSA-87", "ES384")
SIGNATURE_LEN = {"ML-DSA-87": 4627, "ES384": 96}
SIGNS = ["protected", "2E", "payload"]
# The order of the base point of P-384 (SEC 2, version 2, section 2.5.1).
P384_ORDER = int("ffffffffffffffffffffffffffffffffffffffffffffffff"
                 "c7634d81f4372ddf581a0db248b0a77aecec196accc52973", 16)
# The `typ` of each kind, by the `schema` of its payload (record 0002, rule 1.1).
TYP_OF_SCHEMA = {
    "equipage.root/1": "equipage-root-v1+json",
    "equipage.delegation/1": "equipage-delegation-v1+json",
    "equipage.profile/1": "equipage-profile-v1+json",
    "equipage.snapshot/1": "equipage-snapshot-v1+json",
    "equipage.release/1": "equipage-release-v1+json",
}


class Failure(Exception):
    pass


def second_signature(signature):
    """The other valid ES384 signature over the same input: R, then n - S."""
    s = int.from_bytes(signature[48:], "big")
    return signature[:48] + (P384_ORDER - s).to_bytes(48, "big")


def reverse_entries(fill):
    """The sibling of an envelope's fill: its entries in the other order."""
    return dict(fill, signatures=list(reversed(fill["signatures"])))


def b64u(data):
    return base64.urlsafe_b64encode(data).rstrip(b"=")


def text_of(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


class OpenSsl:
    """The pinned `openssl`, run as rule 4.6 of record 0007 says."""

    def __init__(self, scratch):
        program = shutil.which("openssl")
        if program is None:
            raise Failure("no openssl on the PATH")
        self.program = program
        self.scratch = scratch
        self.config = os.path.join(scratch, "openssl.cnf")
        with open(self.config, "wb"):
            pass
        self.calls = 0
        version = self.run(["version"]).decode("ascii", "replace")
        if not version.startswith("OpenSSL 3.5."):
            raise Failure("openssl is not 3.5: " + version.strip())

    def run(self, args):
        self.calls += 1
        done = subprocess.run(
            [self.program] + args,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            env={"HOME": self.scratch, "TMPDIR": self.scratch, "OPENSSL_CONF": self.config},
            cwd=self.scratch,
            check=False,
        )
        if done.returncode != 0 or done.stderr:
            raise Failure(
                "openssl %s: exit %d: %s"
                % (args[0], done.returncode, done.stderr.decode("utf-8", "replace").strip())
            )
        return done.stdout

    def sha384_hex(self, path):
        out = self.run(["dgst", "-sha384", "-r", path]).decode("ascii")
        digest = out.split(" ", 1)[0]
        if len(digest) != 96:
            raise Failure("openssl dgst gave no SHA-384 for " + path)
        return digest

    def signature_of(self, alg, key_path, data, context=None):
        """The signature of `data` under the private key at `key_path`, as
        the tool writes it, R then S for ES384; the length is judged by the
        caller. The context of ML-DSA is empty unless `context` is given."""
        source = os.path.join(self.scratch, "input")
        target = os.path.join(self.scratch, "signature")
        with open(source, "wb") as handle:
            handle.write(data)
        if alg == "ML-DSA-87":
            # Pure mode, the empty context unless a variant gives one.
            options = ["-pkeyopt", "deterministic:1"]
            if context is not None:
                options += ["-pkeyopt", "context-string:" + context]
            self.run(["pkeyutl", "-sign", "-rawin", "-inkey", key_path, "-keyform", "DER",
                      "-in", source, "-out", target] + options)
            with open(target, "rb") as handle:
                signature = handle.read()
        else:
            if context is not None:
                raise Failure("a context string for an %s signature: only ML-DSA-87 has one" % alg)
            self.run(["pkeyutl", "-sign", "-rawin", "-digest", "sha384", "-inkey", key_path,
                      "-keyform", "DER", "-in", source, "-out", target, "-pkeyopt", "nonce-type:1"])
            with open(target, "rb") as handle:
                signature = r_and_s(handle.read())
        os.remove(source)
        os.remove(target)
        return signature

    def sign(self, alg, key_path, data):
        """The signature of `data` under the private key at `key_path`, in
        the form of record 0002, rule 1.10."""
        signature = self.signature_of(alg, key_path, data)
        if len(signature) != SIGNATURE_LEN[alg]:
            raise Failure("a %s signature of %d bytes" % (alg, len(signature)))
        return signature

    def sign_variant(self, alg, key_path, data, context, name):
        """The signature of a variant: over `data`, under `context` for
        ML-DSA-87 when it is given. A variant of another length is another
        witness, a case of `not-judged`, and is refused."""
        signature = self.signature_of(alg, key_path, data, context)
        if len(signature) != SIGNATURE_LEN[alg]:
            raise Failure("variant `%s`: a %s signature of %d bytes: a signature of another length is no invalid half" % (name, alg, len(signature)))
        return signature


def der_length(data, at):
    first = data[at]
    if first < 0x80:
        return first, at + 1
    count = first & 0x7F
    if count != 1:
        raise Failure("a DER length of %d bytes in an ECDSA signature" % count)
    return data[at + 1], at + 2


def r_and_s(der):
    """R then S, each 48 bytes, big-endian, from a DER `Ecdsa-Sig-Value`."""
    if not der or der[0] != 0x30:
        raise Failure("an ECDSA signature that is no DER SEQUENCE")
    length, at = der_length(der, 1)
    if at + length != len(der):
        raise Failure("an ECDSA signature with bytes after its SEQUENCE")
    halves = []
    for _ in range(2):
        if der[at] != 0x02:
            raise Failure("an ECDSA signature whose SEQUENCE holds no INTEGER")
        length, at = der_length(der, at + 1)
        value = der[at:at + length].lstrip(b"\x00")
        if len(value) > 48:
            raise Failure("an ECDSA integer of more than 48 bytes")
        halves.append(value.rjust(48, b"\x00"))
        at += length
    if at != len(der):
        raise Failure("an ECDSA signature with bytes after S")
    return halves[0] + halves[1]


def check_plan(plan):
    """Refuses a plan of another shape, by name, before anything is signed."""

    def need(fits, what):
        if not fits:
            raise Failure("the plan is malformed: " + what)

    def strings(values):
        return all(isinstance(value, str) for value in values)

    need(isinstance(plan, dict), "it is no object")
    for section in ("builds", "payloads", "envelopes", "bundles"):
        need(isinstance(plan.get(section), dict), "`%s` is no object" % section)
    for path, document in plan["payloads"].items():
        need(path.startswith("payloads/") and isinstance(document, dict), "payload `%s`" % path)
    for name, spec in plan["envelopes"].items():
        need(isinstance(spec, dict) and set(spec) - {"pinned"} == {"payload", "typ", "signers"}
             and strings([spec["payload"], spec["typ"], spec.get("pinned", "")])
             and isinstance(spec["signers"], list) and spec["signers"] and strings(spec["signers"]),
             "envelope `%s`: `payload`, `typ`, a list of `signers`, maybe `pinned`" % name)
    for name, spec in plan["bundles"].items():
        need(isinstance(spec, dict) and set(spec) == {"root", "delegation", "profile", "snapshot"}
             and strings(spec.values()), "bundle `%s`: `root` and its three envelopes" % name)
    for name, spec in plan["builds"].items():
        need(isinstance(spec, dict) and set(spec) == {"root", "snapshot_not_before"}
             and strings(spec.values()), "build `%s`: `root` and `snapshot_not_before`" % name)
    need(isinstance(plan.get("variants"), list), "`variants` is no list")
    seen = set()
    for spec in plan["variants"]:
        need(isinstance(spec, dict) and {"name", "envelope", "signer", "alg", "kind"} <= set(spec)
             and strings([spec["name"], spec["envelope"], spec["signer"], spec["alg"], spec["kind"]]),
             "a variant: `name`, `envelope`, `signer`, `alg` and `kind`")
        name = spec["name"]
        need(re.fullmatch(r"[a-z0-9][a-z0-9-]*", name) is not None and name not in seen,
             "variant `%s`: a name of lowercase words, once" % name)
        seen.add(name)
        need(spec["envelope"] in plan["envelopes"]
             and spec["signer"] in plan["envelopes"][spec["envelope"]]["signers"]
             and spec["alg"] in ALGS,
             "variant `%s`: an envelope of the plan, one of its signers, an algorithm" % name)
        kind = spec["kind"]
        fields = {"name", "envelope", "signer", "alg", "kind"}
        if kind == "signature-byte-flipped":
            fields |= {"offset"}
            need(type(spec.get("offset")) is int and 0 <= spec["offset"] < SIGNATURE_LEN[spec["alg"]],
                 "variant `%s`: an `offset` inside the signature" % name)
        elif kind == "input-byte-flipped":
            fields |= {"offset", "target"}
            need(spec.get("target") in ("payload", "protected") and type(spec.get("offset")) is int
                 and spec["offset"] >= 0,
                 "variant `%s`: a `target`, payload or protected, and an `offset`" % name)
        elif kind == "context-string":
            fields |= {"context"}
            need(spec["alg"] == "ML-DSA-87" and isinstance(spec.get("context"), str) and spec["context"],
                 "variant `%s`: a non-empty `context` for ML-DSA-87" % name)
        elif kind == "second-signature":
            need(spec["alg"] == "ES384",
                 "variant `%s`: only an ES384 signature gives a second one" % name)
        else:
            need(False, "variant `%s`: `kind` is signature-byte-flipped, input-byte-flipped, context-string or second-signature" % name)
        need(set(spec) == fields, "variant `%s`: only the members of its kind" % name)


class Generator:
    def __init__(self, root, out, openssl):
        self.root = root
        self.out = out
        self.openssl = openssl
        self.written = {}
        self.envelopes = {}
        with open(os.path.join(root, "keys/test/manifest.json"), "rb") as handle:
            manifest = json.loads(handle.read())
        self.signers = {signer["id"]: signer for signer in manifest["signers"]}

    def write(self, relative, data):
        if isinstance(data, str):
            data = data.encode("utf-8")
        parts = relative.split("/")
        if os.path.isabs(relative) or any(part in ("", ".", "..") for part in parts):
            raise Failure("`%s` is no plain relative path under the output directory" % relative)
        path = os.path.join(self.out, relative)
        if os.path.exists(path):
            raise Failure(relative + " is written twice")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as handle:
            handle.write(data)
        self.written[relative] = self.openssl.sha384_hex(path)

    def segment(self, role, data):
        """Share exact bytes within one role, independent of envelope order."""
        source = os.path.join(self.openssl.scratch, "segment")
        with open(source, "wb") as handle:
            handle.write(data)
        digest = self.openssl.sha384_hex(source)
        path = "segments/%s/%s.b64u" % (role, digest)
        if path not in self.written:
            self.write(path, data)
        elif self.read(path) != data:
            raise Failure("conflicting segment bytes at " + path)
        return path

    def ownership(self):
        manifest = {"version": 1, "files": self.written}
        self.write("gen/ownership.json", json.dumps(manifest, sort_keys=True, separators=(",", ":")) + "\n")

    def read(self, relative):
        """A file this run wrote, else the file of the tree it reads."""
        for base in (self.out, self.root):
            path = os.path.join(base, relative)
            if os.path.isfile(path):
                with open(path, "rb") as handle:
                    return handle.read()
        raise Failure(relative + " is neither planned nor in the tree")

    def signer(self, name):
        if name not in self.signers:
            raise Failure("`%s` is no signer of the manifest" % name)
        return self.signers[name]

    def expand(self, value):
        """A payload of the plan with each `{"$signer": id}` replaced by the
        signer of record 0002, rule 2.1: its identifier and its two raw
        public keys, from the manifest."""
        if isinstance(value, dict):
            if list(value) == ["$signer"]:
                if not isinstance(value["$signer"], str):
                    raise Failure("a `$signer` that is no signer identifier: %r" % (value["$signer"],))
                signer = self.signer(value["$signer"])
                return {"id": signer["id"],
                        "keys": {alg: signer["keys"][alg]["raw"] for alg in ALGS}}
            return {name: self.expand(member) for name, member in value.items()}
        if isinstance(value, list):
            return [self.expand(item) for item in value]
        return value

    def payloads(self, plan):
        for relative, document in plan.items():
            self.write(relative, text_of(self.expand(document)))

    def envelope(self, name, spec):
        payload = self.read(spec["payload"])
        # The issuer signs a document under the `typ` of its kind: a plan
        # that names another is refused, never signed.
        try:
            document = json.loads(payload)
        except ValueError as error:
            raise Failure("`%s` names a payload that is no JSON: %s" % (name, error))
        schema = document.get("schema") if isinstance(document, dict) else None
        if not isinstance(schema, str):
            raise Failure("`%s` names a payload with no string `schema`" % name)
        if TYP_OF_SCHEMA.get(schema) != spec["typ"]:
            raise Failure("`%s` signs a payload of schema `%s` under `typ` `%s`" % (name, schema, spec["typ"]))
        payload_segment = b64u(payload)
        entries = []
        info = {"payload": payload_segment, "entries": {}}
        self.envelopes[name] = info
        for signer_name in spec["signers"]:
            signer = self.signer(signer_name)
            for alg in ALGS:
                key = signer["keys"][alg]
                header = '{"alg":"%s","kid":"%s","typ":"%s"}' % (alg, key["kid"], spec["typ"])
                protected = b64u(header.encode("ascii"))
                signing_input = protected + b"." + payload_segment
                signature = self.openssl.sign(alg, os.path.join(self.root, key["private"]), signing_input)
                info["entries"][(signer_name, alg)] = {
                    "protected": protected, "private": os.path.join(self.root, key["private"])}
                entries.append({
                    "protected": {"segment": self.segment("protected", protected), "header": header},
                    "signature": {"segment": self.segment("signature", b64u(signature)), "alg": alg,
                                  "key": {"signer": signer_name}, "signs": SIGNS,
                                  "expect": "verifies"},
                })
        fill = {"payload": {"clear": spec["payload"]},
                "signatures": entries}
        info["fill"] = fill
        self.recipes(name, "envelope/1", fill, spec.get("pinned"), reverse_entries)

    def variant(self, spec):
        """One invalid half of an envelope: the entry of the signer and the
        algorithm signed over one input or one context other than its own, or
        its signature with one byte flipped, declared `fails` in a copy of the
        envelope's recipe, with its sibling. A second signature is an entry
        more, declared `verifies`."""
        name, kind, alg = spec["name"], spec["kind"], spec["alg"]
        info = self.envelopes[spec["envelope"]]
        entry = info["entries"][(spec["signer"], alg)]
        protected, payload = entry["protected"], info["payload"]
        signing_input = protected + b"." + payload
        context = None
        if kind == "input-byte-flipped":
            segment = payload if spec["target"] == "payload" else protected
            if spec["offset"] >= len(segment):
                raise Failure("variant `%s`: an `offset` beyond the %s segment" % (name, spec["target"]))
            flipped = bytearray(segment)
            flipped[spec["offset"]] ^= 0x01
            if spec["target"] == "payload":
                signing_input = protected + b"." + bytes(flipped)
            else:
                signing_input = bytes(flipped) + b"." + payload
        elif kind == "context-string":
            context = spec["context"]
        signature = self.openssl.sign_variant(alg, entry["private"], signing_input, context, name)
        if kind == "signature-byte-flipped":
            changed = bytearray(signature)
            changed[spec["offset"]] ^= 0x01
            signature = bytes(changed)
        elif kind == "second-signature":
            signature = second_signature(signature)
        segment_path = self.segment("signature", b64u(signature))
        fill = json.loads(json.dumps(info["fill"]))
        for position, item in enumerate(fill["signatures"]):
            held = item["signature"]
            if held["key"]["signer"] != spec["signer"] or held["alg"] != alg:
                continue
            if kind == "second-signature":
                added = json.loads(json.dumps(item))
                added["signature"]["segment"] = segment_path
                fill["signatures"].insert(position + 1, added)
                break
            held["segment"] = segment_path
            held["expect"] = "fails"
        self.recipes("%s-%s" % (spec["envelope"], name), "envelope/1", fill, None, reverse_entries)

    def bundle(self, name, spec):
        root_path = os.path.join(self.out, spec["root"])
        if not os.path.isfile(root_path):
            root_path = os.path.join(self.root, spec["root"])
        fill = {
            "root": {"literal": self.openssl.sha384_hex(root_path), "derivation": "root-fingerprint",
                     "parts": [{"file": spec["root"]}]},
            "delegation": {"recipe": spec["delegation"]},
            "profile": {"recipe": spec["profile"]},
            "snapshot": {"recipe": spec["snapshot"]},
        }

        def reverse(fill):
            other = dict(fill)
            for member in ("delegation", "profile", "snapshot"):
                other[member] = {"recipe": fill[member]["recipe"] + "-reversed"}
            return other

        self.recipes(name, "bundle/1", fill, None, reverse)

    def recipes(self, name, template, fill, pinned, reverse):
        sibling = name + "-reversed"
        recipe = {"recipe_format": 1, "template": template, "permutation_of": sibling}
        if pinned is not None:
            recipe["pinned"] = pinned
        recipe["fill"] = fill
        self.write("recipes/%s.json" % name, text_of(recipe))
        self.write("recipes/%s.json" % sibling,
                   text_of({"recipe_format": 1, "template": template, "permutation_of": name,
                            "fill": reverse(fill)}))

    def builds(self, plan):
        entries = {}
        for name, spec in plan.items():
            root_path = os.path.join(self.out, spec["root"])
            entries[name] = {"root": spec["root"], "fingerprint": self.openssl.sha384_hex(root_path),
                             "snapshot_not_before": spec["snapshot_not_before"]}
        self.write("build.json", text_of({"build_format": 1, "entries": entries}))


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--root", required=True, help="the conformance tree to read")
    parser.add_argument("--out", required=True, help="a directory to create and write into")
    parser.add_argument("--plan", help="the plan; gen/plan.json of the root by default")
    args = parser.parse_args()
    root = os.path.abspath(args.root)
    out = os.path.abspath(args.out)
    if os.path.lexists(out):
        print("generate: %s exists: the output directory is created by this run" % out, file=sys.stderr)
        return 2
    os.makedirs(out)
    with open(args.plan or os.path.join(root, "gen/plan.json"), "rb") as handle:
        plan = json.loads(handle.read())
    if not isinstance(plan, dict) or plan.get("plan_format") != 1:
        print("generate: the plan is not of plan_format 1", file=sys.stderr)
        return 2
    home = os.environ.get("HOME")
    if not home or not os.path.isdir(home):
        print("generate: HOME names no directory for the scratch", file=sys.stderr)
        return 2
    try:
        check_plan(plan)
        with tempfile.TemporaryDirectory(dir=home) as scratch:
            openssl = OpenSsl(scratch)
            generator = Generator(root, out, openssl)
            generator.payloads(plan["payloads"])
            for name, spec in plan["envelopes"].items():
                generator.envelope(name, spec)
            for name, spec in plan["bundles"].items():
                generator.bundle(name, spec)
            for spec in plan["variants"]:
                generator.variant(spec)
            generator.builds(plan["builds"])
            generator.ownership()
    except Failure as failure:
        print("generate: " + str(failure), file=sys.stderr)
        return 1
    print("generate: %d files written, %d openssl calls" % (len(generator.written), openssl.calls))
    return 0


if __name__ == "__main__":
    sys.exit(main())
