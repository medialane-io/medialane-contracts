use super::common::*;
use medialane_collections::RoyaltyArgs;
use mpl_core::types::PluginAuthority;
use solana_sdk::signature::{Keypair, Signer};

#[test]
fn create_collection_records_creator_and_locks_metadata() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let receiver = Keypair::new().pubkey();
    let core_collection = create_collection(
        &mut svm,
        &creator,
        Some(RoyaltyArgs {
            receiver,
            basis_points: 500,
        }),
    );

    let record = read_collection(&svm, &core_collection);
    assert_eq!(record.creator, creator.pubkey());
    assert_eq!(record.next_id, 1);

    let core = read_core_collection(&svm, &core_collection);
    assert_eq!(core.base.update_authority, collection_pda(&core_collection));
    assert_eq!(core.base.name, "Works");
    assert_eq!(core.base.uri, "ipfs://collection");
    assert!(core.plugin_list.immutable_metadata.is_some());

    let royalties = core.plugin_list.royalties.expect("royalties");
    assert_eq!(royalties.royalties.basis_points, 500);
    assert_eq!(royalties.royalties.creators.len(), 1);
    assert_eq!(royalties.royalties.creators[0].address, receiver);
    assert_eq!(
        royalties.base.authority,
        PluginAuthority::Address {
            address: creator.pubkey()
        }
        .into()
    );
}

#[test]
fn create_collection_without_royalty() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let core_collection = create_collection(&mut svm, &creator, None);
    let core = read_core_collection(&svm, &core_collection);
    assert!(core.plugin_list.royalties.is_none());
    assert!(core.plugin_list.immutable_metadata.is_some());
}

#[test]
fn create_collection_rejects_royalty_above_100_percent() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let core_collection = Keypair::new();
    let ix = create_collection_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection.pubkey(),
        Some(RoyaltyArgs {
            receiver: creator.pubkey(),
            basis_points: 10_001,
        }),
    );
    let err = send(&mut svm, &creator, &[&creator, &core_collection], &[ix]).unwrap_err();
    assert!(err.contains("RoyaltyTooHigh"), "{err}");
}

#[test]
fn a_separate_payer_can_fund_collection_creation() {
    let mut svm = setup();
    let payer = funded(&mut svm);
    let creator = Keypair::new();
    let core_collection = Keypair::new();
    let ix = create_collection_ix(
        &payer.pubkey(),
        &creator.pubkey(),
        &core_collection.pubkey(),
        None,
    );
    send(
        &mut svm,
        &payer,
        &[&payer, &creator, &core_collection],
        &[ix],
    )
    .unwrap();
    assert_eq!(
        read_collection(&svm, &core_collection.pubkey()).creator,
        creator.pubkey()
    );
}

#[test]
fn creator_cannot_mint_around_the_program() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let core_collection = create_collection(&mut svm, &creator, None);
    let asset = Keypair::new();
    let ix = mpl_core::instructions::CreateV2Builder::new()
        .asset(asset.pubkey())
        .collection(Some(core_collection))
        .authority(Some(creator.pubkey()))
        .payer(creator.pubkey())
        .owner(Some(creator.pubkey()))
        .name("Outside".to_string())
        .uri("ipfs://outside".to_string())
        .instruction();
    assert!(send(&mut svm, &creator, &[&creator, &asset], &[ix]).is_err());
}

#[test]
fn collection_metadata_cannot_be_changed() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let core_collection = create_collection(&mut svm, &creator, None);
    let ix = mpl_core::instructions::UpdateCollectionV1Builder::new()
        .collection(core_collection)
        .payer(creator.pubkey())
        .authority(Some(creator.pubkey()))
        .new_name("Renamed".to_string())
        .instruction();
    assert!(send(&mut svm, &creator, &[&creator], &[ix]).is_err());
    assert_eq!(
        read_core_collection(&svm, &core_collection).base.name,
        "Works"
    );
}
