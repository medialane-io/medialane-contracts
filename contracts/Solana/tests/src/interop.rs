use crate::collections::common::{
    copy_pda, create_collection, create_edition_ix, edition_pda, funded, mint_edition_ix,
    read_asset, send, setup,
};
use crate::marketplace::common::register_ix;
use crate::marketplace::test_fulfill_sol::fulfill_sol_ix;
use medialane_collections::RoyaltyArgs;
use medialane_marketplace::Side;
use solana_sdk::{
    clock::Clock,
    signature::{Keypair, Signer},
};

#[test]
fn marketplace_sells_an_edition_copy_and_pays_the_royalty() {
    let mut svm = setup();
    svm.add_program_from_file(
        medialane_marketplace::ID,
        "../target/deploy/medialane_marketplace.so",
    )
    .expect("marketplace .so, run `anchor build` first");
    let creator = funded(&mut svm);
    let seller = funded(&mut svm);
    let buyer = funded(&mut svm);
    let receiver = Keypair::new().pubkey();
    svm.airdrop(&receiver, 1_000_000_000).unwrap();

    let core_collection = create_collection(
        &mut svm,
        &creator,
        Some(RoyaltyArgs {
            receiver,
            basis_points: 500,
        }),
    );
    let ix = create_edition_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection,
        1,
        Some(10),
    );
    send(&mut svm, &creator, &[&creator], &[ix]).unwrap();
    let edition = edition_pda(&core_collection, 1);
    let ix = mint_edition_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection,
        &edition,
        1,
        &seller.pubkey(),
    );
    send(&mut svm, &creator, &[&creator], &[ix]).unwrap();
    let asset = copy_pda(&edition, 1);

    let now = svm.get_sysvar::<Clock>().unix_timestamp;
    let ix = register_ix(
        &seller.pubkey(),
        &asset,
        &core_collection,
        1,
        Side::Listing,
        None,
        1_000_000_000,
        1000,
        now,
        0,
        0,
    );
    send(&mut svm, &seller, &[&seller], &[ix]).unwrap();

    let before = svm.get_balance(&receiver).unwrap();
    let ix = fulfill_sol_ix(
        &buyer.pubkey(),
        &seller.pubkey(),
        1,
        &asset,
        &core_collection,
        &[receiver],
    );
    send(&mut svm, &buyer, &[&buyer], &[ix]).unwrap();

    assert_eq!(read_asset(&svm, &asset).base.owner, buyer.pubkey());
    assert_eq!(svm.get_balance(&receiver).unwrap() - before, 50_000_000);
}
