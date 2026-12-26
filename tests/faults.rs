use bid_engine::{Auction, AuctionResult, AuctionType, Bid};

fn run(mut a: Auction, bids: &[(&str, f64)]) -> AuctionResult {
    a.open().unwrap();
    for &(who, amount) in bids {
        let _ = a.place_bid(Bid::new(who, amount));
    }
    a.close().unwrap();
    a.settle().unwrap()
}

#[test]
fn vickrey_single_bid_under_reserve_is_no_sale() {
    let a = Auction::new(AuctionType::Vickrey).with_reserve(100.0);
    let r = run(a, &[("a", 10.0)]);
    assert_eq!((r.winner, r.winning_amount), (None, 0.0));
}

#[test]
fn english_and_dutch_respect_the_reserve() {
    let a = Auction::new(AuctionType::English).with_reserve(100.0);
    assert!(run(a, &[("a", 10.0)]).winner.is_none());
    let a = Auction::new(AuctionType::Dutch)
        .with_starting_price(50.0)
        .with_reserve(100.0);
    assert!(run(a, &[("a", 60.0)]).winner.is_none());
}

#[test]
fn dutch_bid_below_the_price_does_not_win() {
    let mut a = Auction::new(AuctionType::Dutch).with_starting_price(200.0);
    a.open().unwrap();
    assert!(a.place_bid(Bid::new("a", 1.0)).is_err());
    a.place_bid(Bid::new("b", 250.0)).unwrap();
    a.close().unwrap();
    assert_eq!(a.settle().unwrap().winning_amount, 200.0);
}

#[test]
fn sealed_tie_goes_to_the_first_bid() {
    let a = Auction::new(AuctionType::Sealed);
    let r = run(a, &[("first", 10.0), ("second", 10.0)]);
    assert_eq!(r.winner.as_deref(), Some("first"));
}

#[test]
fn impossible_numbers_are_refused() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(Auction::new(AuctionType::Sealed)
            .with_reserve(bad)
            .open()
            .is_err());
    }
    let mut a = Auction::new(AuctionType::Sealed);
    a.open().unwrap();
    assert!(a.place_bid(Bid::new("a", f64::INFINITY)).is_err());
}

#[test]
fn unsold_auctions_do_not_lower_the_average_price() {
    let mut h = bid_engine::history::AuctionHistory::new();
    h.record(&run(Auction::new(AuctionType::Sealed), &[("a", 10.0)]));
    h.record(&run(Auction::new(AuctionType::Sealed), &[]));
    assert_eq!(h.average_clearing_price(), 10.0);
}

#[test]
fn a_negative_bundle_allocates_nothing() {
    let pool = bid_engine::allocation::ResourceAllocator::new(10.0, "gpu");
    let out = pool.allocate_fixed_bundle(&[Bid::new("a", 1.0)], -5.0);
    assert_eq!(out.total_allocated, 0.0);
}
