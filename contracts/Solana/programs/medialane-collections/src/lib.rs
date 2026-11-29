use anchor_lang::prelude::*;
use mpl_core::instructions::{CreateCollectionV2CpiBuilder, CreateV2CpiBuilder};
use mpl_core::types::{
    Creator, Edition as CoreEdition, ImmutableMetadata, Plugin, PluginAuthority,
    PluginAuthorityPair, Royalties, RuleSet,
};

declare_id!("GySG6pSj1H6AsBro16Khb6LxwvTADybGfg3oNDM3dTTn");

#[program]
pub mod medialane_collections {
    use super::*;

    pub fn create_collection(
        ctx: Context<CreateCollection>,
        name: String,
        uri: String,
        royalty: Option<RoyaltyArgs>,
    ) -> Result<()> {
        let mut plugins = vec![PluginAuthorityPair {
            plugin: Plugin::ImmutableMetadata(ImmutableMetadata {}),
            authority: None,
        }];
        if let Some(royalty) = royalty {
            require!(
                royalty.basis_points <= 10_000,
                CollectionsError::RoyaltyTooHigh
            );
            plugins.push(PluginAuthorityPair {
                plugin: Plugin::Royalties(Royalties {
                    basis_points: royalty.basis_points,
                    creators: vec![Creator {
                        address: royalty.receiver,
                        percentage: 100,
                    }],
                    rule_set: RuleSet::None,
                }),
                authority: Some(PluginAuthority::Address {
                    address: ctx.accounts.creator.key(),
                }),
            });
        }

        let core_collection = ctx.accounts.core_collection.key();
        let bump = [ctx.bumps.collection];
        let collection_seeds: &[&[u8]] = &[b"collection", core_collection.as_ref(), &bump];
        CreateCollectionV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
            .collection(&ctx.accounts.core_collection.to_account_info())
            .update_authority(Some(&ctx.accounts.collection.to_account_info()))
            .payer(&ctx.accounts.payer.to_account_info())
            .system_program(&ctx.accounts.system_program.to_account_info())
            .name(name.clone())
            .uri(uri.clone())
            .plugins(plugins)
            .invoke_signed(&[collection_seeds])?;

        let collection = &mut ctx.accounts.collection;
        collection.creator = ctx.accounts.creator.key();
        collection.next_id = 1;
        collection.bump = ctx.bumps.collection;

        emit!(CollectionCreated {
            collection: core_collection,
            creator: collection.creator,
            name,
            uri,
        });
        Ok(())
    }

    pub fn mint_token(ctx: Context<MintToken>, name: String, uri: String) -> Result<()> {
        let core_collection = ctx.accounts.core_collection.key();
        let id = ctx.accounts.collection.next_id;
        let id_bytes = id.to_le_bytes();
        let collection_bump = [ctx.accounts.collection.bump];
        let asset_bump = [ctx.bumps.asset];
        let collection_seeds: &[&[u8]] =
            &[b"collection", core_collection.as_ref(), &collection_bump];
        let asset_seeds: &[&[u8]] = &[b"asset", core_collection.as_ref(), &id_bytes, &asset_bump];

        CreateV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
            .asset(&ctx.accounts.asset.to_account_info())
            .collection(Some(&ctx.accounts.core_collection.to_account_info()))
            .authority(Some(&ctx.accounts.collection.to_account_info()))
            .payer(&ctx.accounts.payer.to_account_info())
            .owner(Some(&ctx.accounts.recipient.to_account_info()))
            .system_program(&ctx.accounts.system_program.to_account_info())
            .name(name)
            .uri(uri.clone())
            .invoke_signed(&[collection_seeds, asset_seeds])?;

        ctx.accounts.collection.next_id = id.checked_add(1).ok_or(CollectionsError::Overflow)?;

        emit!(TokenMinted {
            collection: core_collection,
            asset: ctx.accounts.asset.key(),
            id,
            recipient: ctx.accounts.recipient.key(),
            uri,
        });
        Ok(())
    }

    pub fn create_edition(
        ctx: Context<CreateEdition>,
        name: String,
        uri: String,
        max_supply: Option<u32>,
    ) -> Result<()> {
        require!(max_supply != Some(0), CollectionsError::InvalidMaxSupply);
        let id = ctx.accounts.collection.next_id;
        ctx.accounts.collection.next_id = id.checked_add(1).ok_or(CollectionsError::Overflow)?;

        let edition = &mut ctx.accounts.edition;
        edition.core_collection = ctx.accounts.core_collection.key();
        edition.id = id;
        edition.max_supply = max_supply;
        edition.minted = 0;
        edition.name = name.clone();
        edition.uri = uri.clone();
        edition.bump = ctx.bumps.edition;

        emit!(EditionCreated {
            collection: edition.core_collection,
            edition: edition.key(),
            id,
            max_supply,
            name,
            uri,
        });
        Ok(())
    }

    pub fn mint_edition(ctx: Context<MintEdition>) -> Result<()> {
        let edition = &ctx.accounts.edition;
        let number = edition
            .minted
            .checked_add(1)
            .ok_or(CollectionsError::Overflow)?;
        if let Some(max_supply) = edition.max_supply {
            require!(number <= max_supply, CollectionsError::SoldOut);
        }

        let core_collection = ctx.accounts.core_collection.key();
        let edition_key = edition.key();
        let number_bytes = number.to_le_bytes();
        let collection_bump = [ctx.accounts.collection.bump];
        let asset_bump = [ctx.bumps.asset];
        let collection_seeds: &[&[u8]] =
            &[b"collection", core_collection.as_ref(), &collection_bump];
        let asset_seeds: &[&[u8]] = &[b"copy", edition_key.as_ref(), &number_bytes, &asset_bump];

        CreateV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
            .asset(&ctx.accounts.asset.to_account_info())
            .collection(Some(&ctx.accounts.core_collection.to_account_info()))
            .authority(Some(&ctx.accounts.collection.to_account_info()))
            .payer(&ctx.accounts.payer.to_account_info())
            .owner(Some(&ctx.accounts.recipient.to_account_info()))
            .system_program(&ctx.accounts.system_program.to_account_info())
            .name(edition.name.clone())
            .uri(edition.uri.clone())
            .plugins(vec![PluginAuthorityPair {
                plugin: Plugin::Edition(CoreEdition { number }),
                authority: Some(PluginAuthority::None),
            }])
            .invoke_signed(&[collection_seeds, asset_seeds])?;

        ctx.accounts.edition.minted = number;

        emit!(EditionMinted {
            collection: core_collection,
            edition: edition_key,
            asset: ctx.accounts.asset.key(),
            number,
            recipient: ctx.accounts.recipient.key(),
        });
        Ok(())
    }

    pub fn close_edition(ctx: Context<CloseEdition>) -> Result<()> {
        let edition = &mut ctx.accounts.edition;
        edition.max_supply = Some(edition.minted);

        emit!(EditionClosed {
            collection: edition.core_collection,
            edition: edition.key(),
            supply: edition.minted,
        });
        Ok(())
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RoyaltyArgs {
    pub receiver: Pubkey,
    pub basis_points: u16,
}

#[account]
pub struct Collection {
    pub creator: Pubkey,
    pub next_id: u64,
    pub bump: u8,
}

impl Collection {
    pub const SPACE: usize = 8 + 32 + 8 + 1;
}

#[account]
pub struct Edition {
    pub core_collection: Pubkey,
    pub id: u64,
    pub max_supply: Option<u32>,
    pub minted: u32,
    pub name: String,
    pub uri: String,
    pub bump: u8,
}

impl Edition {
    pub fn space(name: &str, uri: &str) -> usize {
        8 + 32 + 8 + 5 + 4 + 4 + name.len() + 4 + uri.len() + 1
    }
}

#[derive(Accounts)]
pub struct CreateCollection<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub creator: Signer<'info>,
    #[account(mut)]
    pub core_collection: Signer<'info>,
    #[account(
        init,
        payer = payer,
        space = Collection::SPACE,
        seeds = [b"collection", core_collection.key().as_ref()],
        bump
    )]
    pub collection: Account<'info, Collection>,
    /// CHECK: constrained to the Metaplex Core program id.
    #[account(address = mpl_core::ID)]
    pub mpl_core_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MintToken<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub creator: Signer<'info>,
    /// CHECK: bound to the collection record by its seeds; validated by mpl-core.
    #[account(mut)]
    pub core_collection: UncheckedAccount<'info>,
    #[account(
        mut,
        has_one = creator @ CollectionsError::NotCreator,
        seeds = [b"collection", core_collection.key().as_ref()],
        bump = collection.bump
    )]
    pub collection: Account<'info, Collection>,
    /// CHECK: new asset address, derived from the collection and token id.
    #[account(
        mut,
        seeds = [b"asset", core_collection.key().as_ref(), &collection.next_id.to_le_bytes()],
        bump
    )]
    pub asset: UncheckedAccount<'info>,
    /// CHECK: any address may receive the asset.
    pub recipient: UncheckedAccount<'info>,
    /// CHECK: constrained to the Metaplex Core program id.
    #[account(address = mpl_core::ID)]
    pub mpl_core_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(name: String, uri: String)]
pub struct CreateEdition<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub creator: Signer<'info>,
    /// CHECK: bound to the collection record by its seeds.
    pub core_collection: UncheckedAccount<'info>,
    #[account(
        mut,
        has_one = creator @ CollectionsError::NotCreator,
        seeds = [b"collection", core_collection.key().as_ref()],
        bump = collection.bump
    )]
    pub collection: Account<'info, Collection>,
    #[account(
        init,
        payer = payer,
        space = Edition::space(&name, &uri),
        seeds = [b"edition", core_collection.key().as_ref(), &collection.next_id.to_le_bytes()],
        bump
    )]
    pub edition: Account<'info, Edition>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MintEdition<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub creator: Signer<'info>,
    /// CHECK: bound to the collection record by its seeds; validated by mpl-core.
    #[account(mut)]
    pub core_collection: UncheckedAccount<'info>,
    #[account(
        has_one = creator @ CollectionsError::NotCreator,
        seeds = [b"collection", core_collection.key().as_ref()],
        bump = collection.bump
    )]
    pub collection: Account<'info, Collection>,
    #[account(
        mut,
        seeds = [b"edition", core_collection.key().as_ref(), &edition.id.to_le_bytes()],
        bump = edition.bump
    )]
    pub edition: Account<'info, Edition>,
    /// CHECK: new asset address, derived from the edition and copy number.
    #[account(
        mut,
        seeds = [b"copy", edition.key().as_ref(), &edition.minted.saturating_add(1).to_le_bytes()],
        bump
    )]
    pub asset: UncheckedAccount<'info>,
    /// CHECK: any address may receive the asset.
    pub recipient: UncheckedAccount<'info>,
    /// CHECK: constrained to the Metaplex Core program id.
    #[account(address = mpl_core::ID)]
    pub mpl_core_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CloseEdition<'info> {
    pub creator: Signer<'info>,
    /// CHECK: bound to the collection record by its seeds.
    pub core_collection: UncheckedAccount<'info>,
    #[account(
        has_one = creator @ CollectionsError::NotCreator,
        seeds = [b"collection", core_collection.key().as_ref()],
        bump = collection.bump
    )]
    pub collection: Account<'info, Collection>,
    #[account(
        mut,
        seeds = [b"edition", core_collection.key().as_ref(), &edition.id.to_le_bytes()],
        bump = edition.bump
    )]
    pub edition: Account<'info, Edition>,
}

#[event]
pub struct CollectionCreated {
    pub collection: Pubkey,
    pub creator: Pubkey,
    pub name: String,
    pub uri: String,
}

#[event]
pub struct TokenMinted {
    pub collection: Pubkey,
    pub asset: Pubkey,
    pub id: u64,
    pub recipient: Pubkey,
    pub uri: String,
}

#[event]
pub struct EditionCreated {
    pub collection: Pubkey,
    pub edition: Pubkey,
    pub id: u64,
    pub max_supply: Option<u32>,
    pub name: String,
    pub uri: String,
}

#[event]
pub struct EditionMinted {
    pub collection: Pubkey,
    pub edition: Pubkey,
    pub asset: Pubkey,
    pub number: u32,
    pub recipient: Pubkey,
}

#[event]
pub struct EditionClosed {
    pub collection: Pubkey,
    pub edition: Pubkey,
    pub supply: u32,
}

#[error_code]
pub enum CollectionsError {
    #[msg("caller is not the collection creator")]
    NotCreator,
    #[msg("royalty basis points exceed 10000")]
    RoyaltyTooHigh,
    #[msg("edition size must be at least 1")]
    InvalidMaxSupply,
    #[msg("edition is sold out")]
    SoldOut,
    #[msg("arithmetic overflow")]
    Overflow,
}
