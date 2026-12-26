#!/bin/sh
# Measures the OpenSSL 3.5 command lines the conformance tools rely on
# (decision record 0007, section 4): key forms, encodings, signing inputs,
# outcomes and timings. Run inside the sandbox only:
#   devbox run -- task -x envelope:measure
#   devbox run -- task -x envelope:measure WRITE=1   (passes --write)
#
# Every step that serves as an oracle (a success of a command used, a
# verification, a failed verification, a tool error) is checked against its
# class and recorded, normalised, in an outcomes file. The run then compares
# that file byte for byte with conformance/gen/openssl-outcomes.txt, the
# committed authority (decision record 0007, section 4, rule 2): a
# difference exits 1, a missing committed file exits 2. With --write the
# fresh file is left in the scratch, its path printed, and the run exits 2:
# a write run compares nothing, so it never passes.
#
# Every file is written under a fresh directory of $TMPDIR, which the sandbox
# places in its scratch. The keys are generated at each run and never leave
# that directory. Each step states the exit status it expects; the script
# prints every step, normalised, and exits 1 when one differs, 2 when the
# OpenSSL minor is not the pinned 3.5.
#
# Printed paths: <scratch> is the run directory, <fresh> the directory of
# the import in a fresh scratch, <tid> the thread prefix of an OpenSSL error,
# <bytes> the content of an ASN.1 dump, which holds private key material.

set -u

write=0
case ${1:-} in
    --write) write=1 ;;
    '') ;;
    *) echo "usage: $0 [--write]" >&2; exit 2 ;;
esac
committed=$(dirname "$0")/../conformance/gen/openssl-outcomes.txt

run=$(mktemp -d "${TMPDIR:?TMPDIR is unset: run through the sandbox}/envelope.XXXXXX") || exit 2
fresh=$(mktemp -d "$TMPDIR/fresh.XXXXXX") || exit 2
cd "$run" || exit 2

# Rule 4.6 of decision record 0007: an empty OpenSSL configuration.
: > empty.cnf
OPENSSL_CONF=$run/empty.cnf
export OPENSSL_CONF

failures=0

cat > outcomes.txt <<'HEADER'
# Exact outcomes of the OpenSSL command lines of the conformance tools,
# decision record 0007, section 4, rule 2. Written by
# scripts/measure-envelope.sh; regenerate with
# `devbox run -- task -x envelope:measure WRITE=1`, never by hand.
# The error lines hold source line numbers: the file is bound to the
# OpenSSL patch release recorded first, and a new pin means a new file.
# <scratch> and <fresh> are run directories, <tid> the thread prefix of an
# error.
HEADER

norm() {
    sed -e "s#$fresh#<fresh>#g" -e "s#$run#<scratch>#g" \
        -e 's#[0-9A-F]\{8,16\}:error:#<tid>:error:#' \
        -e 's#\[HEX DUMP\]:[0-9A-F]*#[HEX DUMP]:<bytes>#'
}

# step EXPECTED LABEL COMMAND...: runs COMMAND, prints its exit status,
# standard output and error, and counts a failure when the status differs.
step() {
    expected=$1
    label=$2
    shift 2
    "$@" > step.out 2> step.err
    rc=$?
    printf '\n### %s\n$ %s\nexit=%s (expected %s)\n' "$label" "$*" "$rc" "$expected" | norm
    sed 's/^/stdout| /' step.out | norm
    sed 's/^/stderr| /' step.err | norm
    { echo "exit=$rc"; cat step.out step.err; } | norm > last.norm
    if [ "$rc" != "$expected" ]; then
        echo "MISMATCH: $label"
        failures=$((failures + 1))
    fi
}

# oracle CLASS EXPECTED LABEL COMMAND...: a step whose outcome is recorded
# in the outcomes file and checked against its CLASS:
#   verified        exit 0, stdout exactly the success line, stderr empty
#   failed:NAME     exit 1, stdout exactly the failure line, stderr one line
#                   holding 030000EA and "NAME digest_verify"
#   failed-silent   exit 1, stdout exactly the failure line, stderr empty
#   dverified       exit 0, stdout exactly `Verified OK`, stderr empty (dgst)
#   dfailed:NAME    exit 1, stdout exactly `Verification failure`; ECDSA: stderr
#                   one line holding 030000EA and "ECDSA digest_verify";
#                   ML-DSA-87: two lines, 030000EA with "ML-DSA-87
#                   digest_verify", then 0300008B "no digest set" (dgst)
#   failed-range    exit 1, stdout exactly the failure line, stderr one line:
#                   0800009C, `ossl_ecdsa_simple_verify_sig:bad signature`
#                   (an R or an S outside the range of the curve's order)
#   failed-infinity exit 1, stdout exactly the failure line, stderr two
#                   lines: 0800006A `point at infinity`, then 08080010
#                   `ossl_ecdsa_simple_verify_sig:EC lib`
#   key-load        exit 1, stdout empty, stderr exactly three lines: the
#                   public key not found in the file, the store error
#                   1608010C, and `pkeyutl: Error loading key`
#   tool-error      exit not 0, stdout empty, stderr not empty and without
#                   030000EA
#   partial-error   exit not 0, stdout and stderr not empty, stderr without
#                   030000EA (dgst over a list with a missing file)
#   silent          exit 0, stdout and stderr empty
#   printed         exit 0, stdout not empty, stderr empty
oracle() {
    class=$1
    shift
    step "$@"
    label=$2
    shift 2
    {
        printf '\n### %s\n$ %s\nexit=%s\n' "$label" "$*" "$rc"
        sed 's/^/stdout| /' step.out
        sed 's/^/stderr| /' step.err
    } | norm >> outcomes.txt
    success='Signature Verified Successfully'
    failure='Signature Verification Failure'
    stdout=$(cat step.out)
    errlines=$(wc -l < step.err | tr -d ' ')
    case $class in
        verified)
            [ "$rc" = 0 ] && [ "$stdout" = "$success" ] && [ ! -s step.err ] ;;
        failed:*)
            [ "$rc" = 1 ] && [ "$stdout" = "$failure" ] && [ "$errlines" = 1 ] &&
                grep -q '030000EA' step.err && grep -qF "${class#failed:} digest_verify" step.err ;;
        failed-silent)
            [ "$rc" = 1 ] && [ "$stdout" = "$failure" ] && [ ! -s step.err ] ;;
        dverified)
            [ "$rc" = 0 ] && [ "$stdout" = 'Verified OK' ] && [ ! -s step.err ] ;;
        dfailed:ML-DSA-87)
            [ "$rc" = 1 ] && [ "$stdout" = 'Verification failure' ] && [ "$errlines" = 2 ] &&
                sed -n 1p step.err | grep -q '030000EA.*ML-DSA-87 digest_verify:$' &&
                sed -n 2p step.err | grep -q ':error:0300008B:digital envelope routines:evp_md_init_internal:no digest set:crypto/evp/digest\.c:[0-9]*:$' ;;
        dfailed:ECDSA)
            [ "$rc" = 1 ] && [ "$stdout" = 'Verification failure' ] && [ "$errlines" = 1 ] &&
                grep -q '030000EA' step.err && grep -qF 'ECDSA digest_verify' step.err ;;
        failed-range)
            [ "$rc" = 1 ] && [ "$stdout" = "$failure" ] && [ "$errlines" = 1 ] &&
                grep -q ':error:0800009C:elliptic curve routines:ossl_ecdsa_simple_verify_sig:bad signature:crypto/ec/ecdsa_ossl\.c:[0-9]*:$' step.err ;;
        failed-infinity)
            [ "$rc" = 1 ] && [ "$stdout" = "$failure" ] && [ "$errlines" = 2 ] &&
                sed -n 1p step.err | grep -q ':error:0800006A:elliptic curve routines:EC_POINT_get_affine_coordinates:point at infinity:crypto/ec/ec_lib\.c:[0-9]*:$' &&
                sed -n 2p step.err | grep -q ':error:08080010:elliptic curve routines:ossl_ecdsa_simple_verify_sig:EC lib:crypto/ec/ecdsa_ossl\.c:[0-9]*:$' ;;
        key-load)
            [ "$rc" = 1 ] && [ ! -s step.out ] && [ "$errlines" = 3 ] &&
                sed -n 1p step.err | grep -q '^Could not find private key of public key from ' &&
                sed -n 2p step.err | grep -q ':error:1608010C:STORE routines:ossl_store_handle_load_result:unsupported:crypto/store/store_result\.c:[0-9]*:provider=default$' &&
                [ "$(sed -n 3p step.err)" = 'pkeyutl: Error loading key' ] ;;
        tool-error)
            [ "$rc" != 0 ] && [ ! -s step.out ] && [ -s step.err ] && ! grep -q '030000EA' step.err ;;
        partial-error)
            [ "$rc" != 0 ] && [ -s step.out ] && [ -s step.err ] && ! grep -q '030000EA' step.err ;;
        silent)
            [ "$rc" = 0 ] && [ ! -s step.out ] && [ ! -s step.err ] ;;
        printed)
            [ "$rc" = 0 ] && [ -s step.out ] && [ ! -s step.err ] ;;
        *)
            echo "measure: unknown class $class" >&2; exit 2 ;;
    esac
    if [ $? = 0 ]; then
        echo "class ok: $class"
    else
        echo "MISMATCH: class $class of $label"
        failures=$((failures + 1))
    fi
}

# fact LABEL CONDITION...: a check on files, counted like a step.
fact() {
    label=$1
    shift
    if "$@"; then
        echo "fact ok: $label"
    else
        echo "MISMATCH: fact $label"
        failures=$((failures + 1))
    fi
}

size_is() { [ "$(wc -c < "$1" | tr -d ' ')" = "$2" ]; }
size_of() { printf '%s: %s bytes\n' "$1" "$(wc -c < "$1" | tr -d ' ')"; }
same() { cmp -s "$1" "$2"; }
differ() { ! cmp -s "$1" "$2"; }

py() { python3 -I -c "$@"; }

# Base64url without padding of the bytes of a file.
b64url() {
    py 'import base64, sys; sys.stdout.write(base64.urlsafe_b64encode(open(sys.argv[1], "rb").read()).rstrip(b"=").decode())' "$1"
}

hex() { py 'import sys; sys.stdout.write(open(sys.argv[1], "rb").read().hex())' "$1"; }

# flip FILE OFFSET OUT: copies FILE with the byte at OFFSET inverted.
flip() {
    py 'import sys; b = bytearray(open(sys.argv[1], "rb").read()); b[int(sys.argv[2])] ^= 0xFF; open(sys.argv[3], "wb").write(b)' "$1" "$2" "$3"
}

# spki_conf RAW OUT KIND: the asn1parse -genconf text of a
# SubjectPublicKeyInfo around a raw public key; KIND is mldsa or ec.
spki_conf() {
    {
        echo 'asn1=SEQUENCE:spki'
        echo '[spki]'
        echo 'alg=SEQUENCE:alg'
        echo "key=FORMAT:HEX,BITSTRING:$(hex "$1")"
        echo '[alg]'
        if [ "$3" = mldsa ]; then
            echo 'oid=OID:2.16.840.1.101.3.4.3.19'
        else
            echo 'oid=OID:id-ecPublicKey'
            echo 'curve=OID:secp384r1'
        fi
    } > "$2"
}

# der_to_rs DER OUT: R then S, 48 bytes each, from the two INTEGER lines
# asn1parse prints for an Ecdsa-Sig-Value.
der_to_rs() {
    openssl asn1parse -inform DER -in "$1" > rs.parse || return 1
    py '
import sys
ints = [l.rsplit(":", 1)[1].strip() for l in open(sys.argv[1]) if "INTEGER" in l]
if len(ints) != 2:
    sys.exit("expected two INTEGER lines, got %d" % len(ints))
out = b"".join(bytes.fromhex(i.rjust(96, "0")) for i in ints)
if len(out) != 96:
    sys.exit("an integer is longer than 48 bytes")
open(sys.argv[2], "wb").write(out)
' rs.parse "$2"
}

# rs_to_der RS OUT: the DER Ecdsa-Sig-Value of R then S, through asn1parse.
rs_to_der() {
    r=$(py 'import sys; sys.stdout.write(open(sys.argv[1], "rb").read()[:48].hex())' "$1")
    s=$(py 'import sys; sys.stdout.write(open(sys.argv[1], "rb").read()[48:].hex())' "$1")
    printf 'asn1=SEQUENCE:sig\n[sig]\nr=INTEGER:0x%s\ns=INTEGER:0x%s\n' "$r" "$s" > rs.cnf
    openssl asn1parse -genconf rs.cnf -noout -out "$2"
}

# ms N COMMAND...: the wall time of each of N runs of COMMAND, milliseconds.
ms() {
    py '
import subprocess, sys, time
n, argv = int(sys.argv[1]), sys.argv[2:]
times = []
for _ in range(n):
    start = time.perf_counter()
    rc = subprocess.run(argv, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode
    times.append((time.perf_counter() - start) * 1000)
    if rc != 0:
        sys.exit("exit %d" % rc)
times.sort()
print("ms each: " + " ".join("%.1f" % t for t in times) + "; median %.1f" % times[len(times) // 2])
' "$@"
}

# timed LABEL COMMAND...: prints the wall time of five runs of COMMAND; a
# run that fails counts as a mismatch.
timed() {
    printf '%s: ' "$1"
    shift
    if ! ms 5 "$@"; then
        echo "MISMATCH: timing of $*"
        failures=$((failures + 1))
    fi
}

echo '## Tools'
oracle printed 0 'openssl version' openssl version
case $(cat step.out) in
    'OpenSSL 3.5.'*) ;;
    *) echo 'refused: the OpenSSL minor is not the pinned 3.5'; exit 2 ;;
esac
step 0 'python version, isolated' python3 -I -c 'import sys; print(sys.version.split()[0], "isolated" if sys.flags.isolated else "not isolated")'

echo
echo '## Keys and their private forms'
step 0 'ML-DSA-87 key, PKCS#8 DER, seed only' \
    openssl genpkey -algorithm ML-DSA-87 -provparam ml-dsa.output_formats=seed-only -outform DER -out mldsa.p8.der
oracle silent 0 'the same key, default PKCS#8 form (seed and expanded key)' \
    openssl pkey -inform DER -in mldsa.p8.der -outform DER -out mldsa.seed-priv.p8.der
oracle silent 0 'the same key, expanded key only' \
    openssl pkey -provparam ml-dsa.output_formats=priv-only -inform DER -in mldsa.p8.der -outform DER -out mldsa.priv-only.p8.der
step 0 'P-384 key, named curve, the DER genpkey writes' \
    openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-384 -pkeyopt ec_param_enc:named_curve -outform DER -out es384.sec1.der
oracle silent 0 'the same key, PKCS#8 DER' \
    openssl pkcs8 -topk8 -nocrypt -inform DER -in es384.sec1.der -outform DER -out es384.p8.der
for f in mldsa.p8.der mldsa.seed-priv.p8.der mldsa.priv-only.p8.der es384.sec1.der es384.p8.der; do size_of "$f"; done
step 0 'ML-DSA private form, structure' openssl asn1parse -inform DER -in mldsa.p8.der -i
step 0 'P-384 key as genpkey writes it, structure' openssl asn1parse -inform DER -in es384.sec1.der -i
step 0 'P-384 private form, PKCS#8, structure' openssl asn1parse -inform DER -in es384.p8.der -i
fact 'the seed-only form is 54 bytes' size_is mldsa.p8.der 54

echo
echo '## Public keys and their encodings'
oracle silent 0 'ML-DSA-87 public key, SubjectPublicKeyInfo DER' \
    openssl pkey -inform DER -in mldsa.p8.der -pubout -outform DER -out mldsa.spki.der
oracle silent 0 'P-384 public key, SubjectPublicKeyInfo DER, uncompressed point' \
    openssl pkey -inform DER -in es384.p8.der -pubout -outform DER -out es384.spki.der
oracle silent 0 'P-384 public key, compressed point' \
    openssl pkey -inform DER -in es384.p8.der -pubout -ec_conv_form compressed -outform DER -out es384.compressed.spki.der
for f in mldsa.spki.der es384.spki.der es384.compressed.spki.der; do size_of "$f"; done
tail -c 2592 mldsa.spki.der > mldsa.pub
tail -c 97 es384.spki.der > es384.pub
fact 'ML-DSA-87 raw public key is 2592 bytes' size_is mldsa.pub 2592
fact 'P-384 raw public key is 97 bytes' size_is es384.pub 97
fact 'P-384 raw public key starts with 0x04' [ "$(hex es384.pub | cut -c1-2)" = 04 ]
spki_conf mldsa.pub mldsa.spki.cnf mldsa
spki_conf es384.pub es384.spki.cnf ec
oracle silent 0 'raw ML-DSA-87 key to SubjectPublicKeyInfo, asn1parse -genconf' \
    openssl asn1parse -genconf mldsa.spki.cnf -noout -out mldsa.rebuilt.spki.der
oracle silent 0 'raw P-384 point to SubjectPublicKeyInfo, asn1parse -genconf' \
    openssl asn1parse -genconf es384.spki.cnf -noout -out es384.rebuilt.spki.der
fact 'rebuilt ML-DSA-87 SubjectPublicKeyInfo equals the exported one' same mldsa.rebuilt.spki.der mldsa.spki.der
fact 'rebuilt P-384 SubjectPublicKeyInfo equals the exported one' same es384.rebuilt.spki.der es384.spki.der

echo
echo '## Import of each private form in a fresh scratch'
cp mldsa.p8.der es384.p8.der es384.sec1.der mldsa.priv-only.p8.der "$fresh/"
oracle silent 0 'fresh scratch: ML-DSA-87 seed-only form to its public key' \
    openssl pkey -inform DER -in "$fresh/mldsa.p8.der" -pubout -outform DER -out "$fresh/mldsa.spki.der"
oracle silent 0 'fresh scratch: ML-DSA-87 expanded-key form to its public key' \
    openssl pkey -inform DER -in "$fresh/mldsa.priv-only.p8.der" -pubout -outform DER -out "$fresh/mldsa.priv-only.spki.der"
oracle silent 0 'fresh scratch: P-384 form to its public key' \
    openssl pkey -inform DER -in "$fresh/es384.p8.der" -pubout -outform DER -out "$fresh/es384.spki.der"
fact 'fresh ML-DSA-87 seed-only public key equals the original' same "$fresh/mldsa.spki.der" mldsa.spki.der
fact 'fresh ML-DSA-87 expanded-key public key equals the original' same "$fresh/mldsa.priv-only.spki.der" mldsa.spki.der
oracle silent 0 'fresh scratch: P-384 key as genpkey writes it, to its public key' \
    openssl pkey -inform DER -in "$fresh/es384.sec1.der" -pubout -outform DER -out "$fresh/es384.sec1.spki.der"
fact 'fresh P-384 public key equals the original' same "$fresh/es384.spki.der" es384.spki.der
fact 'fresh P-384 public key from the genpkey form equals the original' same "$fresh/es384.sec1.spki.der" es384.spki.der
oracle tool-error 1 'a configuration that disables the seed-only input form refuses the key' \
    openssl pkey -provparam ml-dsa.input_formats=priv-only -inform DER -in "$fresh/mldsa.p8.der" -pubout -outform DER -out "$fresh/refused.der"

echo
echo '## The two signing inputs of one signer'
printf '%s' '{"schema":"equipage.profile/1","measure":"test only"}' > payload.json
payload=$(b64url payload.json)
printf 'ML-DSA-87\000' > kid.mldsa.in && cat mldsa.pub >> kid.mldsa.in
printf 'ES384\000' > kid.es384.in && cat es384.pub >> kid.es384.in
openssl dgst -sha384 -binary -out kid.mldsa.bin kid.mldsa.in
openssl dgst -sha384 -binary -out kid.es384.bin kid.es384.in
kid_mldsa=$(b64url kid.mldsa.bin)
kid_es384=$(b64url kid.es384.bin)
fact 'the ML-DSA-87 kid is 64 characters' [ ${#kid_mldsa} = 64 ]
fact 'the ES384 kid is 64 characters' [ ${#kid_es384} = 64 ]
printf '{"alg":"ML-DSA-87","kid":"%s","typ":"equipage-profile-v1+json"}' "$kid_mldsa" > protected.mldsa.json
printf '{"alg":"ES384","kid":"%s","typ":"equipage-profile-v1+json"}' "$kid_es384" > protected.es384.json
printf '%s.%s' "$(b64url protected.mldsa.json)" "$payload" > input.mldsa
printf '%s.%s' "$(b64url protected.es384.json)" "$payload" > input.es384
for f in payload.json protected.mldsa.json protected.es384.json input.mldsa input.es384; do size_of "$f"; done
fact 'the two inputs differ' differ input.mldsa input.es384
fact 'the two inputs share the payload segment' \
    [ "$(cut -d. -f2 input.mldsa)" = "$(cut -d. -f2 input.es384)" ]

echo
echo '## Sign and verify'
oracle silent 0 'ML-DSA-87 sign, raw input, empty context' \
    openssl pkeyutl -sign -rawin -inkey mldsa.p8.der -keyform DER -in input.mldsa -out sig.mldsa
oracle silent 0 'ES384 sign, raw input, SHA-384' \
    openssl pkeyutl -sign -rawin -digest sha384 -inkey es384.p8.der -keyform DER -in input.es384 -out sig.es384.der
size_of sig.mldsa
size_of sig.es384.der
fact 'ML-DSA-87 signature is 4627 bytes' size_is sig.mldsa 4627
step 0 'ES384 signature, DER structure' openssl asn1parse -inform DER -in sig.es384.der
step 0 'ES384 DER to R then S' der_to_rs sig.es384.der sig.es384.rs
size_of sig.es384.rs
fact 'ES384 R then S is 96 bytes' size_is sig.es384.rs 96
step 0 'ES384 R then S to DER, asn1parse -genconf' rs_to_der sig.es384.rs sig.es384.rebuilt.der
fact 'rebuilt DER equals the signed DER' same sig.es384.rebuilt.der sig.es384.der
oracle verified 0 'ML-DSA-87 verify, public key from the fresh scratch' \
    openssl pkeyutl -verify -rawin -pubin -inkey "$fresh/mldsa.spki.der" -keyform DER -in input.mldsa -sigfile sig.mldsa
oracle verified 0 'ES384 verify, signature rebuilt from R then S, key rebuilt from the raw point' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.rebuilt.spki.der -keyform DER -in input.es384 -sigfile sig.es384.rebuilt.der
oracle silent 0 'fresh scratch control: ML-DSA-87 signed by the imported key, verified by the original public key' \
    openssl pkeyutl -sign -rawin -inkey "$fresh/mldsa.p8.der" -keyform DER -in input.mldsa -out "$fresh/control.mldsa"
oracle verified 0 'fresh scratch control: ML-DSA-87, verify' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile "$fresh/control.mldsa"
oracle silent 0 'fresh scratch control: ES384 signed by the imported key' \
    openssl pkeyutl -sign -rawin -digest sha384 -inkey "$fresh/es384.p8.der" -keyform DER -in input.es384 -out "$fresh/control.es384.der"
oracle verified 0 'fresh scratch control: ES384, verify' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.spki.der -keyform DER -in input.es384 -sigfile "$fresh/control.es384.der"

echo
echo '## Failed verifications'
flip input.mldsa 0 input.mldsa.flipped
flip input.es384 0 input.es384.flipped
flip sig.mldsa 2000 sig.mldsa.flipped
flip sig.es384.rs 40 sig.es384.rs.flipped
rs_to_der sig.es384.rs.flipped sig.es384.flipped.der
oracle failed:ML-DSA-87 1 'ML-DSA-87, one input byte flipped' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa.flipped -sigfile sig.mldsa
cp last.norm fail.mldsa.input.norm
oracle failed:ML-DSA-87 1 'ML-DSA-87, one signature byte flipped' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa.flipped
cp last.norm fail.mldsa.sig.norm
oracle failed:ECDSA 1 'ES384, one input byte flipped' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.spki.der -keyform DER -in input.es384.flipped -sigfile sig.es384.der
cp last.norm fail.es384.input.norm
oracle failed:ECDSA 1 'ES384, one byte of R flipped, DER rebuilt' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.spki.der -keyform DER -in input.es384 -sigfile sig.es384.flipped.der
cp last.norm fail.es384.sig.norm
oracle failed-silent 1 'ML-DSA-87 signature verified under the other half of the signer (wrong key type)' \
    openssl pkeyutl -verify -rawin -pubin -inkey es384.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa

echo
echo '## Tool errors'
head -c 4626 sig.mldsa > sig.mldsa.short
printf 'not a key' > garbage.der
oracle tool-error 1 'missing key file' \
    openssl pkeyutl -verify -rawin -pubin -inkey absent.der -keyform DER -in input.mldsa -sigfile sig.mldsa
oracle tool-error 1 'unreadable key: bytes that are not DER' \
    openssl pkeyutl -verify -rawin -pubin -inkey garbage.der -keyform DER -in input.mldsa -sigfile sig.mldsa
# The decoders' error lines depend on the bytes they try, and a raw key
# looks uniformly random: this case uses 2 592 fixed bytes, SHAKE-256 of a
# fixed word, so that its lines are the same at every run. No key is fixed.
py 'import hashlib, sys; open(sys.argv[1], "wb").write(hashlib.shake_256(b"equipage").digest(2592))' fixed.pub
oracle tool-error 1 '2 592 bytes, the length of a raw ML-DSA-87 public key, handed as a key file' \
    openssl pkeyutl -verify -rawin -pubin -inkey fixed.pub -keyform DER -in input.mldsa -sigfile sig.mldsa
oracle failed:ML-DSA-87 1 'ML-DSA-87 signature one byte short' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa.short
cp last.norm short.mldsa.norm
oracle failed-silent 1 'ES384 R then S handed as DER' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.spki.der -keyform DER -in input.es384 -sigfile sig.es384.rs
cp last.norm notder.es384.norm
fact 'each algorithm prints one failure outcome, input or signature flipped' \
    eval 'same fail.mldsa.input.norm fail.mldsa.sig.norm && same fail.es384.input.norm fail.es384.sig.norm'
fact 'ML-DSA-87: a signature one byte short prints exactly the failure outcome' same short.mldsa.norm fail.mldsa.sig.norm
fact 'ES384: R then S handed as DER prints another outcome than a failure' differ notder.es384.norm fail.es384.sig.norm
oracle tool-error 1 'missing signature file' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile absent.sig
oracle tool-error 1 'unknown option' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa -no-such-option
oracle tool-error 1 'unknown -pkeyopt name' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa -pkeyopt no-such-name:1
oracle tool-error 1 'ML-DSA-87 with -digest, which it does not support' \
    openssl pkeyutl -verify -digest sha384 -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa

echo
echo '## Deterministic signing'
oracle silent 0 'ML-DSA-87 deterministic, first' \
    openssl pkeyutl -sign -rawin -inkey mldsa.p8.der -keyform DER -in input.mldsa -out det1.mldsa -pkeyopt deterministic:1
oracle silent 0 'ML-DSA-87 deterministic, second' \
    openssl pkeyutl -sign -rawin -inkey mldsa.p8.der -keyform DER -in input.mldsa -out det2.mldsa -pkeyopt deterministic:1
oracle silent 0 'ML-DSA-87 deterministic, imported in the fresh scratch' \
    openssl pkeyutl -sign -rawin -inkey "$fresh/mldsa.p8.der" -keyform DER -in input.mldsa -out "$fresh/det.mldsa" -pkeyopt deterministic:1
oracle silent 0 'ML-DSA-87 randomised, second signature' \
    openssl pkeyutl -sign -rawin -inkey mldsa.p8.der -keyform DER -in input.mldsa -out sig2.mldsa
fact 'two deterministic ML-DSA-87 signatures are equal' same det1.mldsa det2.mldsa
fact 'the imported key signs the same deterministic bytes' same det1.mldsa "$fresh/det.mldsa"
fact 'two default ML-DSA-87 signatures differ' differ sig.mldsa sig2.mldsa
oracle verified 0 'ML-DSA-87 deterministic signature verifies without the option' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile det1.mldsa
oracle silent 0 'ES384 deterministic (RFC 6979), first' \
    openssl pkeyutl -sign -rawin -digest sha384 -inkey es384.p8.der -keyform DER -in input.es384 -out det1.es384.der -pkeyopt nonce-type:1
oracle silent 0 'ES384 deterministic (RFC 6979), second' \
    openssl pkeyutl -sign -rawin -digest sha384 -inkey es384.p8.der -keyform DER -in input.es384 -out det2.es384.der -pkeyopt nonce-type:1
oracle silent 0 'ES384 randomised, second signature' \
    openssl pkeyutl -sign -rawin -digest sha384 -inkey es384.p8.der -keyform DER -in input.es384 -out sig2.es384.der
oracle silent 0 'ES384 deterministic, imported in the fresh scratch' \
    openssl pkeyutl -sign -rawin -digest sha384 -inkey "$fresh/es384.p8.der" -keyform DER -in input.es384 -out "$fresh/det.es384.der" -pkeyopt nonce-type:1
fact 'two deterministic ES384 signatures are equal' same det1.es384.der det2.es384.der
fact 'the imported P-384 key signs the same deterministic bytes' same det1.es384.der "$fresh/det.es384.der"
fact 'two default ES384 signatures differ' differ sig.es384.der sig2.es384.der
oracle verified 0 'ES384 deterministic signature verifies without the option' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.spki.der -keyform DER -in input.es384 -sigfile det1.es384.der

echo
echo '## A non-empty context'
oracle silent 0 'ML-DSA-87 sign with context "equipage"' \
    openssl pkeyutl -sign -rawin -inkey mldsa.p8.der -keyform DER -in input.mldsa -out ctx.mldsa -pkeyopt context-string:equipage
size_of ctx.mldsa
oracle failed:ML-DSA-87 1 'verify it with the empty context' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile ctx.mldsa
oracle verified 0 'verify it with the same context' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile ctx.mldsa -pkeyopt context-string:equipage
oracle failed:ML-DSA-87 1 'verify the empty-context signature with the context' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa -pkeyopt context-string:equipage

echo
echo '## openssl dgst -verify, the command form that reads an empty message'
: > empty.msg
oracle silent 0 'ML-DSA-87 sign an empty message with dgst' \
    openssl dgst -sign mldsa.p8.der -keyform DER -out empty.mldsa.sig empty.msg
oracle silent 0 'ES384 sign an empty message with dgst, explicit SHA-384' \
    openssl dgst -sha384 -sign es384.p8.der -keyform DER -out empty.es384.der empty.msg
oracle dverified 0 'ML-DSA-87 dgst verify, empty message' \
    openssl dgst -verify mldsa.spki.der -keyform DER -signature empty.mldsa.sig empty.msg
oracle dverified 0 'ES384 dgst verify, empty message, explicit SHA-384' \
    openssl dgst -sha384 -verify es384.spki.der -keyform DER -signature empty.es384.der empty.msg
oracle dverified 0 'ML-DSA-87 dgst verify, a message of the pkeyutl form' \
    openssl dgst -verify mldsa.spki.der -keyform DER -signature sig.mldsa input.mldsa
oracle dverified 0 'ES384 dgst verify, a message of the pkeyutl form, explicit SHA-384' \
    openssl dgst -sha384 -verify es384.spki.der -keyform DER -signature sig.es384.der input.es384
oracle dfailed:ML-DSA-87 1 'ML-DSA-87 dgst verify, one signature byte flipped' \
    openssl dgst -verify mldsa.spki.der -keyform DER -signature sig.mldsa.flipped input.mldsa
oracle dfailed:ML-DSA-87 1 'ML-DSA-87 dgst verify, a signature of the empty message over another message' \
    openssl dgst -verify mldsa.spki.der -keyform DER -signature empty.mldsa.sig input.mldsa
oracle dfailed:ECDSA 1 'ES384 dgst verify, one byte of R flipped, DER rebuilt' \
    openssl dgst -sha384 -verify es384.spki.der -keyform DER -signature sig.es384.flipped.der input.es384
oracle dfailed:ECDSA 1 'ES384 dgst verify, a signature of the empty message over another message' \
    openssl dgst -sha384 -verify es384.spki.der -keyform DER -signature empty.es384.der input.es384
oracle tool-error 1 'ML-DSA-87 dgst verify, missing key file' \
    openssl dgst -verify absent.der -keyform DER -signature empty.mldsa.sig empty.msg
oracle tool-error 1 'ES384 dgst verify, unreadable key, explicit SHA-384' \
    openssl dgst -sha384 -verify garbage.der -keyform DER -signature empty.es384.der empty.msg
oracle tool-error 1 'ML-DSA-87 dgst verify, missing signature file' \
    openssl dgst -verify mldsa.spki.der -keyform DER -signature absent.sig empty.msg
oracle tool-error 1 'ES384 dgst verify, missing message file' \
    openssl dgst -sha384 -verify es384.spki.der -keyform DER -signature empty.es384.der absent.msg

echo
echo '## ES384, the other two shapes of a failed verification'
py '
import hashlib, sys
n = 0xffffffffffffffffffffffffffffffffffffffffffffffffc7634d81f4372ddf581a0db248b0a77aecec196accc52973
gx = 0xaa87ca22be8b05378eb1c71ef320ad746e1d3b628ba79b9859f741e082542a385502f25dbf55296c3a545e3872760ab7
gy = 0x3617de4a96262c6f5d9e98bf9292dc29f8f41dbd289a147ce9da3113b5f0b8c00a60b1ce1d7e819d7a431d7c90ea0e5f
b = lambda v: v.to_bytes(48, "big")
open("g.point", "wb").write(b"\x04" + b(gx) + b(gy))
h = int.from_bytes(hashlib.sha384(open("input.es384", "rb").read()).digest(), "big") % n
# Under the public key G (private key 1), u1 + u2 = (H + R) / S: zero when R = -H.
open("inf.rs", "wb").write(b((n - h) % n) + b(1))
open("zero-r.rs", "wb").write(b(0) + b(1))
open("zero-s.rs", "wb").write(b(1) + b(0))
open("order-r.rs", "wb").write(b(n) + b(1))
'
spki_conf g.point g.spki.cnf ec
oracle silent 0 'P-384 public key of the generator, asn1parse -genconf' \
    openssl asn1parse -genconf g.spki.cnf -noout -out g.spki.der
for name in zero-r zero-s order-r inf; do rs_to_der "$name.rs" "$name.der"; done
oracle failed-range 1 'ES384 verify, R equal to 0' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.spki.der -keyform DER -in input.es384 -sigfile zero-r.der
oracle failed-range 1 'ES384 verify, S equal to 0' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.spki.der -keyform DER -in input.es384 -sigfile zero-s.der
oracle failed-range 1 'ES384 verify, R equal to the order of the curve' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.spki.der -keyform DER -in input.es384 -sigfile order-r.der
oracle failed-infinity 1 'ES384 verify, a signature whose point is the point at infinity' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey g.spki.der -keyform DER -in input.es384 -sigfile inf.der

echo
echo '## A public key of another length than record 0002 rule 2.1 fixes'
py 'import hashlib, sys; w = hashlib.shake_256(b"equipage-key-length").digest(2593); open("short.pub", "wb").write(w[:2591]); open("long.pub", "wb").write(w)'
spki_conf short.pub short.spki.cnf mldsa
spki_conf long.pub long.spki.cnf mldsa
oracle silent 0 'ML-DSA-87 SubjectPublicKeyInfo around 2 591 bytes, asn1parse -genconf' \
    openssl asn1parse -genconf short.spki.cnf -noout -out short.spki.der
oracle silent 0 'ML-DSA-87 SubjectPublicKeyInfo around 2 593 bytes, asn1parse -genconf' \
    openssl asn1parse -genconf long.spki.cnf -noout -out long.spki.der
oracle key-load 1 'ML-DSA-87 verify under a key of 2 591 bytes' \
    openssl pkeyutl -verify -rawin -pubin -inkey short.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa
oracle key-load 1 'ML-DSA-87 verify under a key of 2 593 bytes' \
    openssl pkeyutl -verify -rawin -pubin -inkey long.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa

echo
echo '## Several files hashed in one call'
printf 'abc' > abc.txt
printf 'equipage' > word.txt
oracle printed 0 'SHA-384 of four files, one call' \
    openssl dgst -sha384 -r payload.json abc.txt word.txt empty.cnf
fact 'SHA-384 of "abc" is the FIPS 180-2 value' \
    grep -q '^cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7 \*abc.txt$' step.out
oracle partial-error 1 'one file of the list missing' \
    openssl dgst -sha384 -r payload.json absent.json abc.txt

echo
echo '## Wall time, five runs each'
timed 'one dgst call over four files' \
    openssl dgst -sha384 -r payload.json abc.txt word.txt empty.cnf
timed 'one ML-DSA-87 verification' \
    openssl pkeyutl -verify -rawin -pubin -inkey mldsa.spki.der -keyform DER -in input.mldsa -sigfile sig.mldsa
timed 'one ES384 verification' \
    openssl pkeyutl -verify -rawin -digest sha384 -pubin -inkey es384.spki.der -keyform DER -in input.es384 -sigfile sig.es384.der

echo
echo '## The outcomes against the committed file'
if [ "$write" = 1 ]; then
    echo "measure: wrote $run/outcomes.txt"
    echo 'measure: copy it to conformance/gen/openssl-outcomes.txt; a write run compares nothing'
    [ "$failures" -ne 0 ] && { echo "measure: $failures mismatch(es)"; exit 1; }
    exit 2
fi
if [ ! -f "$committed" ]; then
    echo 'measure: could not judge: conformance/gen/openssl-outcomes.txt is missing'
    [ "$failures" -ne 0 ] && { echo "measure: $failures mismatch(es)"; exit 1; }
    exit 2
fi
if cmp -s "$committed" outcomes.txt; then
    echo 'fact ok: the outcomes equal conformance/gen/openssl-outcomes.txt byte for byte'
else
    echo 'MISMATCH: the outcomes differ from conformance/gen/openssl-outcomes.txt'
    py '
import difflib, sys
a = open(sys.argv[1], encoding="utf-8", errors="replace").readlines()
b = open(sys.argv[2], encoding="utf-8", errors="replace").readlines()
sys.stdout.writelines(difflib.unified_diff(a, b, "committed", "this run"))
' "$committed" outcomes.txt | norm
    failures=$((failures + 1))
fi

echo
if [ "$failures" -ne 0 ]; then
    echo "measure: $failures mismatch(es)"
    exit 1
fi
echo 'measure: every step gave its expected outcome'
