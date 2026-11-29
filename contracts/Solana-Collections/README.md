# Medialane Collections — Solana

Collections of Metaplex Core assets on Solana: unique tokens and numbered
editions inside the same collection. Anyone can create a collection; its
creator is the only minter.

- **Collections.** A creator creates a Core collection with an optional
  royalty (Core Royalties plugin, managed by the creator). The collection's
  name, URI and every asset's metadata are locked forever by the Core
  Immutable Metadata plugin.
- **Unique tokens.** One-of-one assets with sequential ids, minted to any
  recipient.
- **Editions.** An edition has one name and URI and a size set at creation:
  a fixed number of copies, or open. Copies are numbered 1, 2, 3… with a
  permanent Core Edition plugin, never skipped or reused. A fixed size is
  enforced on-chain and can never grow; the creator can close an edition
  early, which sets its size to the copies minted so far.
- **Deterministic addresses.** Tokens, editions and copies live at program
  derived addresses (`asset`, `edition`, `copy` seeds), so each one can be
  located and verified from its collection, id and copy number.
- **Standard assets.** Every token and copy is a plain Core asset, freely
  transferable and tradeable on any Core-compatible marketplace, including the
  Medialane Solana marketplace.

The program is the collection's update authority, so assets enter a collection
only through it. It has no admin, fee or pause, and is deployed immutable with
its upgrade authority removed. Events: `CollectionCreated`, `TokenMinted`,
`EditionCreated`, `EditionMinted`, `EditionClosed`.

## Build & test

    anchor build
    cargo test
