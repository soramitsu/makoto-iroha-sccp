//! Stock SCCP active profile originals, content identities and a changed Ethereum cut.
use iroha_sccp::light_client::profile::{GENESIS_PROFILES, SccpLcProfileCatalogV1};
use std::{env, fs, path::Path};
fn main() {
    let args: Vec<_> = env::args().collect();
    let out = Path::new(&args[1]);
    let p = GENESIS_PROFILES;
    for (name, bytes, hash) in [
        (
            "ethereum",
            p.ethereum.policy_bytes(),
            p.ethereum.profile_hash(),
        ),
        ("bsc", p.bsc.policy_bytes(), p.bsc.profile_hash()),
        ("ton", p.ton.policy_bytes(), p.ton.profile_hash()),
        (
            "ton_testnet",
            p.ton_testnet.policy_bytes(),
            p.ton_testnet.profile_hash(),
        ),
    ] {
        fs::write(out.join(name), bytes).unwrap();
        fs::write(out.join(format!("{name}.hash")), hash).unwrap();
    }
    let mut ethereum = p.ethereum;
    ethereum.genesis_time_s = u64::MAX;
    ethereum.genesis_validators_root[31] ^= 128;
    ethereum.history_storage_address[0] ^= 1;
    fs::write(out.join("ethereum.changed"), ethereum.profile_hash()).unwrap();
    let mut bsc = p.bsc;
    bsc.epoch_length = 0x123456789;
    bsc.supported_from_ms = 5;
    fs::write(out.join("bsc.changed"), bsc.profile_hash()).unwrap();
    let mut ton = p.ton_testnet.with_supported_until_ms(0x8877665544332211);
    ton.zerostate_file_hash[31] ^= 63;
    fs::write(out.join("ton.changed"), ton.profile_hash()).unwrap();
    let catalog = SccpLcProfileCatalogV1::compiled();
    let mut changed = catalog.genesis();
    changed.ethereum.version = 0xaabbccdd;
    changed.bsc.profile_hash = ethereum.profile_hash();
    changed.ton_testnet.profile_hash = ton.profile_hash();
    fs::write(out.join("active.changed"), changed.policy_hash()).unwrap();
    fs::write(out.join("genesis.hash"), catalog.genesis().policy_hash()).unwrap();
}
