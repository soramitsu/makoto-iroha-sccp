# iroha_sccp for Makoto

An Apache-2.0 Kamotsu implementation of the light-client profile commitments in Rust
`iroha_sccp::light_client::profile`. It reconstructs the four compiled genesis
profiles for Ethereum mainnet, BSC mainnet, TON mainnet and TON testnet and computes
their Keccak-256 commitments.

`light_client_profile::ethereum`, `bsc` and `ton` hash the typed fields using the
V1 source-domain prefix, canonical big-endian integers and fixed verifier bounds.
`genesis` returns the version-one selection for all four networks. `policy_hash`
includes each complete version and content identity in the consensus network order.

The native Iroha observer uses this selection as one input of its release confidential
policy. The library covers profile identities. Light-client proof verification is
a separate Rust surface.

Run `kamotsu test --native` in the package. For a live differential against compiled
stock Rust, run `python3 conformance/compare.py --rlib "$SCCP_RLIB" --kamotsu "$KAMOTSU"`.
The driver compares all four compiled profile hashes, the complete selection and
four altered typed selections with Rust.
