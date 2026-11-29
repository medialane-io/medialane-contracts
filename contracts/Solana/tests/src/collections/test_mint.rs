use super::common::*;
use mpl_core::types::UpdateAuthority;
use solana_sdk::signature::{Keypair, Signer};

#[test]
fn creator_mints_unique_tokens_with_sequential_ids() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let recipient = Keypair::new().pubkey();
    let core_collection = create_collection(&mut svm, &creator, None);

    for id in 1..=2u64 {
        let ix = mint_token_ix(
            &creator.pubkey(),
            &creator.pubkey(),
            &core_collection,
            id,
            &recipient,
        );
        send(&mut svm, &creator, &[&creator], &[ix]).unwrap();

        let asset = read_asset(&svm, &asset_pda(&core_collection, id));
        assert_eq!(asset.base.owner, recipient);
        assert_eq!(
            asset.base.update_authority,
            UpdateAuthority::Collection(core_collection)
        );
        assert_eq!(asset.base.name, format!("Work {id}"));
        assert_eq!(asset.base.uri, format!("ipfs://work-{id}"));
        assert!(asset.plugin_list.edition.is_none());
    }

    assert_eq!(read_collection(&svm, &core_collection).next_id, 3);
    assert_eq!(
        read_core_collection(&svm, &core_collection).base.num_minted,
        2
    );
}

#[test]
fn only_the_creator_can_mint() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let other = funded(&mut svm);
    let core_collection = create_collection(&mut svm, &creator, None);

    let ix = mint_token_ix(
        &other.pubkey(),
        &other.pubkey(),
        &core_collection,
        1,
        &other.pubkey(),
    );
    let err = send(&mut svm, &other, &[&other], &[ix]).unwrap_err();
    assert!(err.contains("NotCreator"), "{err}");
}

#[test]
fn mint_requires_the_next_id() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let core_collection = create_collection(&mut svm, &creator, None);

    let ix = mint_token_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection,
        2,
        &creator.pubkey(),
    );
    let err = send(&mut svm, &creator, &[&creator], &[ix]).unwrap_err();
    assert!(err.contains("ConstraintSeeds"), "{err}");
}

#[test]
fn minted_token_metadata_cannot_be_changed() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let core_collection = create_collection(&mut svm, &creator, None);
    let ix = mint_token_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection,
        1,
        &creator.pubkey(),
    );
    send(&mut svm, &creator, &[&creator], &[ix]).unwrap();

    let asset = asset_pda(&core_collection, 1);
    let ix = mpl_core::instructions::UpdateV1Builder::new()
        .asset(asset)
        .collection(Some(core_collection))
        .payer(creator.pubkey())
        .authority(Some(creator.pubkey()))
        .new_uri("ipfs://changed".to_string())
        .instruction();
    assert!(send(&mut svm, &creator, &[&creator], &[ix]).is_err());
    assert_eq!(read_asset(&svm, &asset).base.uri, "ipfs://work-1");
}

#[test]
fn owner_can_transfer_a_minted_token() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let holder = funded(&mut svm);
    let buyer = Keypair::new().pubkey();
    let core_collection = create_collection(&mut svm, &creator, None);
    let ix = mint_token_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection,
        1,
        &holder.pubkey(),
    );
    send(&mut svm, &creator, &[&creator], &[ix]).unwrap();

    let asset = asset_pda(&core_collection, 1);
    let ix = mpl_core::instructions::TransferV1Builder::new()
        .asset(asset)
        .collection(Some(core_collection))
        .payer(holder.pubkey())
        .new_owner(buyer)
        .instruction();
    send(&mut svm, &holder, &[&holder], &[ix]).unwrap();
    assert_eq!(read_asset(&svm, &asset).base.owner, buyer);
}
