use crate::common::*;
use mpl_core::types::{PluginAuthority, UpdateAuthority};
use solana_sdk::signature::{Keypair, Signer};

fn setup_edition(
    max_supply: Option<u32>,
) -> (
    litesvm::LiteSVM,
    Keypair,
    solana_sdk::pubkey::Pubkey,
    solana_sdk::pubkey::Pubkey,
) {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let core_collection = create_collection(&mut svm, &creator, None);
    let ix = create_edition_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection,
        1,
        max_supply,
    );
    send(&mut svm, &creator, &[&creator], &[ix]).unwrap();
    let edition = edition_pda(&core_collection, 1);
    (svm, creator, core_collection, edition)
}

fn mint_copy(
    svm: &mut litesvm::LiteSVM,
    creator: &Keypair,
    core_collection: &solana_sdk::pubkey::Pubkey,
    edition: &solana_sdk::pubkey::Pubkey,
    number: u32,
    recipient: &solana_sdk::pubkey::Pubkey,
) -> Result<(), String> {
    let ix = mint_edition_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        core_collection,
        edition,
        number,
        recipient,
    );
    send(svm, creator, &[creator], &[ix])
}

#[test]
fn create_edition_stores_size_and_metadata() {
    let (svm, _creator, core_collection, edition) = setup_edition(Some(100));
    let record = read_edition(&svm, &edition);
    assert_eq!(record.core_collection, core_collection);
    assert_eq!(record.id, 1);
    assert_eq!(record.max_supply, Some(100));
    assert_eq!(record.minted, 0);
    assert_eq!(record.name, "Sunset");
    assert_eq!(record.uri, "ipfs://sunset");
    assert_eq!(read_collection(&svm, &core_collection).next_id, 2);
}

#[test]
fn edition_rejects_zero_size() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let core_collection = create_collection(&mut svm, &creator, None);
    let ix = create_edition_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection,
        1,
        Some(0),
    );
    let err = send(&mut svm, &creator, &[&creator], &[ix]).unwrap_err();
    assert!(err.contains("InvalidMaxSupply"), "{err}");
}

#[test]
fn only_the_creator_can_create_editions() {
    let mut svm = setup();
    let creator = funded(&mut svm);
    let other = funded(&mut svm);
    let core_collection = create_collection(&mut svm, &creator, None);
    let ix = create_edition_ix(
        &other.pubkey(),
        &other.pubkey(),
        &core_collection,
        1,
        Some(10),
    );
    let err = send(&mut svm, &other, &[&other], &[ix]).unwrap_err();
    assert!(err.contains("NotCreator"), "{err}");
}

#[test]
fn copies_are_numbered_and_carry_the_edition_metadata() {
    let (mut svm, creator, core_collection, edition) = setup_edition(Some(3));
    let recipient = Keypair::new().pubkey();

    for number in 1..=3u32 {
        mint_copy(
            &mut svm,
            &creator,
            &core_collection,
            &edition,
            number,
            &recipient,
        )
        .unwrap();
        let asset = read_asset(&svm, &copy_pda(&edition, number));
        assert_eq!(asset.base.owner, recipient);
        assert_eq!(
            asset.base.update_authority,
            UpdateAuthority::Collection(core_collection)
        );
        assert_eq!(asset.base.name, "Sunset");
        assert_eq!(asset.base.uri, "ipfs://sunset");
        let plugin = asset.plugin_list.edition.expect("edition plugin");
        assert_eq!(plugin.edition.number, number);
        assert_eq!(plugin.base.authority, PluginAuthority::None.into());
    }
    assert_eq!(read_edition(&svm, &edition).minted, 3);
}

#[test]
fn limited_edition_cannot_exceed_its_size() {
    let (mut svm, creator, core_collection, edition) = setup_edition(Some(2));
    let recipient = creator.pubkey();
    mint_copy(
        &mut svm,
        &creator,
        &core_collection,
        &edition,
        1,
        &recipient,
    )
    .unwrap();
    mint_copy(
        &mut svm,
        &creator,
        &core_collection,
        &edition,
        2,
        &recipient,
    )
    .unwrap();
    let err = mint_copy(
        &mut svm,
        &creator,
        &core_collection,
        &edition,
        3,
        &recipient,
    )
    .unwrap_err();
    assert!(err.contains("SoldOut"), "{err}");
}

#[test]
fn copy_numbers_cannot_be_skipped_or_reused() {
    let (mut svm, creator, core_collection, edition) = setup_edition(Some(10));
    let recipient = creator.pubkey();
    assert!(mint_copy(
        &mut svm,
        &creator,
        &core_collection,
        &edition,
        2,
        &recipient
    )
    .is_err());
    mint_copy(
        &mut svm,
        &creator,
        &core_collection,
        &edition,
        1,
        &recipient,
    )
    .unwrap();
    assert!(mint_copy(
        &mut svm,
        &creator,
        &core_collection,
        &edition,
        1,
        &recipient
    )
    .is_err());
}

#[test]
fn only_the_creator_can_mint_copies() {
    let (mut svm, _creator, core_collection, edition) = setup_edition(Some(10));
    let other = funded(&mut svm);
    let err = mint_copy(
        &mut svm,
        &other,
        &core_collection,
        &edition,
        1,
        &other.pubkey(),
    )
    .unwrap_err();
    assert!(err.contains("NotCreator"), "{err}");
}

#[test]
fn open_edition_mints_until_closed() {
    let (mut svm, creator, core_collection, edition) = setup_edition(None);
    let recipient = creator.pubkey();
    for number in 1..=4u32 {
        mint_copy(
            &mut svm,
            &creator,
            &core_collection,
            &edition,
            number,
            &recipient,
        )
        .unwrap();
    }

    let ix = close_edition_ix(&creator.pubkey(), &core_collection, &edition);
    send(&mut svm, &creator, &[&creator], &[ix]).unwrap();
    assert_eq!(read_edition(&svm, &edition).max_supply, Some(4));

    let err = mint_copy(
        &mut svm,
        &creator,
        &core_collection,
        &edition,
        5,
        &recipient,
    )
    .unwrap_err();
    assert!(err.contains("SoldOut"), "{err}");
}

#[test]
fn limited_edition_can_close_early_but_never_grow() {
    let (mut svm, creator, core_collection, edition) = setup_edition(Some(100));
    let recipient = creator.pubkey();
    mint_copy(
        &mut svm,
        &creator,
        &core_collection,
        &edition,
        1,
        &recipient,
    )
    .unwrap();

    let ix = close_edition_ix(&creator.pubkey(), &core_collection, &edition);
    send(&mut svm, &creator, &[&creator], &[ix]).unwrap();
    assert_eq!(read_edition(&svm, &edition).max_supply, Some(1));

    let err = mint_copy(
        &mut svm,
        &creator,
        &core_collection,
        &edition,
        2,
        &recipient,
    )
    .unwrap_err();
    assert!(err.contains("SoldOut"), "{err}");
}

#[test]
fn only_the_creator_can_close_an_edition() {
    let (mut svm, _creator, core_collection, edition) = setup_edition(None);
    let other = funded(&mut svm);
    let ix = close_edition_ix(&other.pubkey(), &core_collection, &edition);
    let err = send(&mut svm, &other, &[&other], &[ix]).unwrap_err();
    assert!(err.contains("NotCreator"), "{err}");
    assert_eq!(read_edition(&svm, &edition).max_supply, None);
}

#[test]
fn editions_and_unique_tokens_share_one_id_sequence() {
    let (mut svm, creator, core_collection, edition) = setup_edition(Some(5));
    let ix = mint_token_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection,
        2,
        &creator.pubkey(),
    );
    send(&mut svm, &creator, &[&creator], &[ix]).unwrap();
    let ix = create_edition_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection,
        3,
        None,
    );
    send(&mut svm, &creator, &[&creator], &[ix]).unwrap();

    assert_eq!(read_edition(&svm, &edition).id, 1);
    assert_eq!(read_edition(&svm, &edition_pda(&core_collection, 3)).id, 3);
    assert_eq!(read_collection(&svm, &core_collection).next_id, 4);
}

#[test]
fn copies_mint_in_batches_within_one_transaction() {
    let (mut svm, creator, core_collection, edition) = setup_edition(Some(10));
    let recipient = Keypair::new().pubkey();
    let ixs: Vec<_> = (1..=3u32)
        .map(|n| {
            mint_edition_ix(
                &creator.pubkey(),
                &creator.pubkey(),
                &core_collection,
                &edition,
                n,
                &recipient,
            )
        })
        .collect();
    send(&mut svm, &creator, &[&creator], &ixs).unwrap();
    assert_eq!(read_edition(&svm, &edition).minted, 3);
}
