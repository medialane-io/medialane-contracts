# Medialane — Solana

Two Anchor programs for Metaplex Core assets, built and tested as one
workspace: `medialane_collections` issues assets and `medialane_marketplace`
trades them. Neither has an admin, fee or pause, and both are deployed
immutable with their upgrade authority removed.

## Collections

`programs/medialane-collections`: collections of unique tokens and numbered
editions. Anyone can create a collection; its creator is the only minter.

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
  transferable and tradeable on any Core-compatible marketplace.

The program is the collection's update authority, so assets enter a collection
only through it. Events: `CollectionCreated`, `TokenMinted`, `EditionCreated`,
`EditionMinted`, `EditionClosed`.

## Marketplace

`programs/medialane-marketplace`: immutable marketplace venue for Metaplex
Core assets. Orders are offerer-signed instructions stored in PDAs with the
protocol's lifecycle: register → fulfill (anyone, caller pays) → cancel;
per-offerer bulk-cancel counter; royalties read live from the Core Royalties
plugin and capped at the seller-signed maximum; settlement via a Core transfer
delegate approved at registration (listings) or an SPL token delegate (bids).
Zero protocol fees.

Same protocol semantics as the Starknet and EVM Medialane venues, expressed
idiomatically for Solana, with one deliberate simplification: orders carry no
separate recipient — a listing's payment goes to the offerer and a bid's asset
goes to the offerer, and a fill delivers to the fulfiller. The
route-to-a-chosen-recipient option of the other venues is dropped. Lifecycle
mutations cannot run inside a fill's settlement window because the Solana
runtime itself prohibits reentrant cross-program invocation.

## Build & test

    anchor build
    cargo test
