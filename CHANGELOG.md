# Changelog

## 0.2.0

Fixed:

- A Vickrey auction with one bid under the reserve sold at the reserve price.
- English and Dutch auctions ignored the reserve.
- A Dutch auction accepted any amount and reported the amount as the price.
- A tied sealed bid went to the last bidder.
- `AuctionResult::settled_at` was never set.
- `average_clearing_price` counted unsold auctions as zero.
- A negative bundle size or resource total gave negative allocations.
- Leaderboard ties came out in random order.

Changed (may need code changes):

- `open` rejects negative or non-finite prices, and a Dutch auction without a starting price or decrement.
- A Dutch bid must meet the current price, and the sale is at that price.
- The first English bid must reach the starting price.
- `dutch_decrement` works only while the auction is open.
- Infinite bids are invalid.
