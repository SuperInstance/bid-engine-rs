//! Every auction type against a direct statement of its rules.
use bid_engine::{Auction, AuctionType, Bid};

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

#[test]
fn results_match_the_rules() {
    let mut r = Rng(61);
    for _ in 0..4000 {
        let kind = [
            AuctionType::English,
            AuctionType::Dutch,
            AuctionType::Sealed,
            AuctionType::Vickrey,
        ][r.below(4) as usize];
        let reserve = r.below(8) as f64;
        let start = 1.0 + r.below(8) as f64;
        let mut a = Auction::new(kind)
            .with_reserve(reserve)
            .with_starting_price(start)
            .with_decrement(1.0);
        a.open().unwrap();
        let mut price = start;
        let mut taken: Vec<(usize, f64)> = Vec::new();
        for who in 0..r.below(6) as usize {
            if kind == AuctionType::Dutch && taken.is_empty() && r.below(2) == 0 {
                a.dutch_decrement().unwrap();
                price = (price - 1.0).max(0.0);
            }
            let amount = r.below(10) as f64;
            let accept = amount > 0.0
                && match kind {
                    AuctionType::English => match taken.last() {
                        Some(&(_, high)) => amount > high,
                        None => amount >= start,
                    },
                    AuctionType::Dutch => taken.is_empty() && price > 0.0 && amount >= price,
                    _ => true,
                };
            let got = a.place_bid(Bid::new(&who.to_string(), amount));
            assert_eq!(got.is_ok(), accept);
            if accept {
                taken.push((who, amount));
            }
        }
        a.close().unwrap();
        let result = a.settle().unwrap();

        // Sort by amount, earlier bid first among equals (the sort is stable).
        let mut ranked = taken.clone();
        ranked.sort_by(|x, y| y.1.total_cmp(&x.1));
        let want = ranked.first().and_then(|&(who, amount)| {
            let paid = match kind {
                AuctionType::Dutch => price,
                AuctionType::Vickrey => ranked.get(1).map_or(reserve, |s| s.1.max(reserve)),
                _ => amount,
            };
            let offer = if kind == AuctionType::Dutch {
                price
            } else {
                amount
            };
            (offer >= reserve).then_some((who.to_string(), paid))
        });
        assert_eq!(result.winner, want.as_ref().map(|w| w.0.clone()));
        assert_eq!(result.winning_amount, want.map_or(0.0, |w| w.1));
    }
}
