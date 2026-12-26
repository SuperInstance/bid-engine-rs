# bid-engine-rs

Auction resolution engine in Rust — English (ascending), Dutch (descending), sealed-bid (first-price), and Vickrey (second-price) auctions with bid evaluation, resource allocation, and full history tracking.

## What This Gives You

- **Four auction types**: English (ascending open-cry), Dutch (descending, first bidder wins), sealed-bid (first-price), and Vickrey (second-price, incentive-compatible)
- **Bid evaluation**: score, rank, and filter bids with configurable criteria
- **Ties**: the first bid placed wins
- **Resource allocation**: single-winner, proportional, and fixed-bundle allocation strategies
- **Auction history**: append-only log with leaderboard, revenue tracking, and settlement records
- **Reserve prices**: nothing is sold below the reserve, in any of the four types. A Vickrey winner pays the second price or the reserve, whichever is higher
- **Full lifecycle**: Pending → Open → Closed → Settled with state machine enforcement

## Quick Start

```rust
use bid_engine::{Auction, AuctionType, Bid};

// Vickrey auction: winner pays second-highest bid
let mut auction = Auction::new(AuctionType::Vickrey).with_reserve(50.0);
auction.open().unwrap();

auction.place_bid(Bid::new("alice", 100.0)).unwrap();
auction.place_bid(Bid::new("bob", 150.0)).unwrap();
auction.place_bid(Bid::new("carol", 120.0)).unwrap();

auction.close().unwrap();
let result = auction.settle().unwrap();

assert_eq!(result.winner.as_deref(), Some("bob"));   // highest bidder wins
assert_eq!(result.winning_amount, 120.0);             // pays second price (carol's bid)
```

```rust
// Dutch auction: price descends, first bidder wins
let mut dutch = Auction::new(AuctionType::Dutch)
    .with_starting_price(200.0)
    .with_decrement(10.0);
dutch.open().unwrap();

// The price drops until someone meets it
for _ in 0..4 {
    dutch.dutch_decrement().unwrap();
}
assert!(dutch.place_bid(Bid::new("low", 150.0)).is_err()); // below the price
dutch.place_bid(Bid::new("buyer", 160.0)).unwrap();        // pays 160
```

## API Reference

### Auction

```rust
impl Auction {
    pub fn new(auction_type: AuctionType) -> Self;
    pub fn with_reserve(self, price: f64) -> Self;
    pub fn with_starting_price(self, price: f64) -> Self;
    pub fn with_decrement(self, step: f64) -> Self;
    pub fn open(&mut self) -> Result<(), String>;
    pub fn place_bid(&mut self, bid: Bid) -> Result<(), String>;
    pub fn close(&mut self) -> Result<(), String>;
    pub fn settle(&mut self) -> Result<AuctionResult, String>;
    pub fn bid_count(&self) -> usize;
    pub fn dutch_decrement(&mut self) -> Result<f64, String>;
}
// The current price is the public field `current_price`.
```

### AuctionType / AuctionState / AuctionResult

```rust
pub enum AuctionType { English, Dutch, Sealed, Vickrey }
pub enum AuctionState { Pending, Open, Closed, Settled, Cancelled }

pub struct AuctionResult {
    pub auction_id: String,
    pub auction_type: AuctionType,
    pub winner: Option<String>,
    pub winning_amount: f64,
    pub clearing_price: f64,
    pub bids_evaluated: usize,
    pub settled_at: Option<f64>, // seconds since 1970
}
```

### Bid

```rust
pub struct Bid {
    pub bidder: String,
    pub amount: f64,
    pub timestamp: f64,
    // also: auction_id, id, metadata, revoked
}

impl Bid {
    pub fn new(bidder: &str, amount: f64) -> Self;
}
```

### Evaluation & Allocation

```rust
// BidEvaluator: score, rank, filter bids
// ResourceAllocator: single-winner, proportional, fixed-bundle
// AuctionHistory: append-only log with leaderboard and revenue
```

`ScoreStrategy::Recency` ranks the earliest bid first.

## How It Fits

Part of the [SuperInstance OpenConstruct](https://github.com/SuperInstance/OpenConstruct) ecosystem.

## Testing

Tests cover the four auction types, reserve prices, evaluation, allocation, history and state changes. The auction rules are also checked against a plain restatement of them on random bids.

## Install

```toml
# Cargo.toml
[dependencies]
bid-engine = "0.2"
```

Requires Rust 2021 edition. Depends on `serde` and `serde_json` for serializable types.

## Version history

- **0.2.0**: reserve prices and Dutch prices are now enforced; ties go to the first bid. See CHANGELOG.md.
- **0.1.0**: first release. See crates.io.

## License

MIT
