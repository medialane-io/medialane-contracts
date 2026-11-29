use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
use litesvm::LiteSVM;
use medialane_collections::{accounts, instruction, Collection, Edition, RoyaltyArgs};
use mpl_core::programs::MPL_CORE_ID;
use solana_sdk::{
    instruction::Instruction,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};

pub fn program_id() -> Pubkey {
    medialane_collections::ID
}

pub fn setup() -> LiteSVM {
    let mut svm = LiteSVM::new();
    svm.add_program_from_file(program_id(), "../target/deploy/medialane_collections.so")
        .expect("program .so, run `anchor build` first");
    svm.add_program_from_file(MPL_CORE_ID, "fixtures/mpl_core.so")
        .expect("mpl_core fixture");
    svm
}

pub fn funded(svm: &mut LiteSVM) -> Keypair {
    let k = Keypair::new();
    svm.airdrop(&k.pubkey(), 10_000_000_000).unwrap();
    k
}

pub fn collection_pda(core_collection: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"collection", core_collection.as_ref()], &program_id()).0
}

pub fn asset_pda(core_collection: &Pubkey, id: u64) -> Pubkey {
    Pubkey::find_program_address(
        &[b"asset", core_collection.as_ref(), &id.to_le_bytes()],
        &program_id(),
    )
    .0
}

pub fn edition_pda(core_collection: &Pubkey, id: u64) -> Pubkey {
    Pubkey::find_program_address(
        &[b"edition", core_collection.as_ref(), &id.to_le_bytes()],
        &program_id(),
    )
    .0
}

pub fn copy_pda(edition: &Pubkey, number: u32) -> Pubkey {
    Pubkey::find_program_address(
        &[b"copy", edition.as_ref(), &number.to_le_bytes()],
        &program_id(),
    )
    .0
}

pub fn send(
    svm: &mut LiteSVM,
    payer: &Keypair,
    signers: &[&Keypair],
    ixs: &[Instruction],
) -> Result<(), String> {
    svm.expire_blockhash();
    let tx = Transaction::new_signed_with_payer(
        ixs,
        Some(&payer.pubkey()),
        signers,
        svm.latest_blockhash(),
    );
    svm.send_transaction(tx)
        .map(|_| ())
        .map_err(|e| format!("{:?} {:?}", e.err, e.meta.logs))
}

pub fn create_collection_ix(
    payer: &Pubkey,
    creator: &Pubkey,
    core_collection: &Pubkey,
    royalty: Option<RoyaltyArgs>,
) -> Instruction {
    Instruction {
        program_id: program_id(),
        accounts: accounts::CreateCollection {
            payer: *payer,
            creator: *creator,
            core_collection: *core_collection,
            collection: collection_pda(core_collection),
            mpl_core_program: MPL_CORE_ID,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::CreateCollection {
            name: "Works".to_string(),
            uri: "ipfs://collection".to_string(),
            royalty,
        }
        .data(),
    }
}

pub fn create_collection(
    svm: &mut LiteSVM,
    creator: &Keypair,
    royalty: Option<RoyaltyArgs>,
) -> Pubkey {
    let core_collection = Keypair::new();
    let ix = create_collection_ix(
        &creator.pubkey(),
        &creator.pubkey(),
        &core_collection.pubkey(),
        royalty,
    );
    send(svm, creator, &[creator, &core_collection], &[ix]).unwrap();
    core_collection.pubkey()
}

pub fn mint_token_ix(
    payer: &Pubkey,
    creator: &Pubkey,
    core_collection: &Pubkey,
    id: u64,
    recipient: &Pubkey,
) -> Instruction {
    Instruction {
        program_id: program_id(),
        accounts: accounts::MintToken {
            payer: *payer,
            creator: *creator,
            core_collection: *core_collection,
            collection: collection_pda(core_collection),
            asset: asset_pda(core_collection, id),
            recipient: *recipient,
            mpl_core_program: MPL_CORE_ID,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::MintToken {
            name: format!("Work {id}"),
            uri: format!("ipfs://work-{id}"),
        }
        .data(),
    }
}

pub fn create_edition_ix(
    payer: &Pubkey,
    creator: &Pubkey,
    core_collection: &Pubkey,
    id: u64,
    max_supply: Option<u32>,
) -> Instruction {
    Instruction {
        program_id: program_id(),
        accounts: accounts::CreateEdition {
            payer: *payer,
            creator: *creator,
            core_collection: *core_collection,
            collection: collection_pda(core_collection),
            edition: edition_pda(core_collection, id),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::CreateEdition {
            name: "Sunset".to_string(),
            uri: "ipfs://sunset".to_string(),
            max_supply,
        }
        .data(),
    }
}

pub fn mint_edition_ix(
    payer: &Pubkey,
    creator: &Pubkey,
    core_collection: &Pubkey,
    edition: &Pubkey,
    number: u32,
    recipient: &Pubkey,
) -> Instruction {
    Instruction {
        program_id: program_id(),
        accounts: accounts::MintEdition {
            payer: *payer,
            creator: *creator,
            core_collection: *core_collection,
            collection: collection_pda(core_collection),
            edition: *edition,
            asset: copy_pda(edition, number),
            recipient: *recipient,
            mpl_core_program: MPL_CORE_ID,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::MintEdition {}.data(),
    }
}

pub fn close_edition_ix(
    creator: &Pubkey,
    core_collection: &Pubkey,
    edition: &Pubkey,
) -> Instruction {
    Instruction {
        program_id: program_id(),
        accounts: accounts::CloseEdition {
            creator: *creator,
            core_collection: *core_collection,
            collection: collection_pda(core_collection),
            edition: *edition,
        }
        .to_account_metas(None),
        data: instruction::CloseEdition {}.data(),
    }
}

pub fn read_collection(svm: &LiteSVM, core_collection: &Pubkey) -> Collection {
    let account = svm.get_account(&collection_pda(core_collection)).unwrap();
    Collection::try_deserialize(&mut account.data.as_slice()).unwrap()
}

pub fn read_edition(svm: &LiteSVM, edition: &Pubkey) -> Edition {
    let account = svm.get_account(edition).unwrap();
    Edition::try_deserialize(&mut account.data.as_slice()).unwrap()
}

pub fn read_asset(svm: &LiteSVM, asset: &Pubkey) -> Box<mpl_core::Asset> {
    let data = svm.get_account(asset).unwrap().data;
    mpl_core::Asset::from_bytes(&data).unwrap()
}

pub fn read_core_collection(svm: &LiteSVM, core_collection: &Pubkey) -> Box<mpl_core::Collection> {
    let data = svm.get_account(core_collection).unwrap().data;
    mpl_core::Collection::from_bytes(&data).unwrap()
}
