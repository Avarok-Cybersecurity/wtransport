# citadel-wtransport-proto

A temporary fork of [`wtransport-proto`](https://crates.io/crates/wtransport-proto) 0.7.2, by Biagio Festa and contributors
([BiagioFesta/wtransport](https://github.com/BiagioFesta/wtransport)). **Unless you need the fixes
below, use `wtransport-proto` itself.** It is here
because [`citadel-wtransport`](https://crates.io/crates/citadel-wtransport) depends on it.

## What differs

Three fixes, all written by contributors to the upstream project, that no `wtransport-proto` release has yet:

- A frame whose bytes arrive in several pieces is read correctly when the read is interrupted part
  way. Before, the bytes already taken were lost, the next ones were misread, and the session
  closed with `H3_EXCESSIVE_LOAD` (263) or `H3_FRAME_UNEXPECTED` (261)
  ([#331](https://github.com/BiagioFesta/wtransport/issues/331), from
  [#334](https://github.com/BiagioFesta/wtransport/pull/334)).
- The length and payload of an unknown frame are skipped, instead of being read as the next frame
  ([#327](https://github.com/BiagioFesta/wtransport/issues/327), from the same pull request).
- Dropping a session that is still exchanging SETTINGS ends its connection. Before, the connection
  could stay open for as long as the peer kept it.

The library is still called `wtransport_proto`, so code written for `wtransport-proto` needs no other change, with one
exception: `read_frame_async` on `StreamBiLocalH3` and `StreamSession` takes `&mut self` instead
of `&self`. The version number follows upstream's.

## When it goes away

Once `wtransport-proto` releases these fixes, this crate gets no more versions and points back to it. Please
send general bugs and features [upstream](https://github.com/BiagioFesta/wtransport).

## License

MIT or Apache-2.0, at your option, as upstream. Copyright (c) 2023 Biagio Festa; see `LICENSE-MIT`
and `LICENSE-APACHE`.
