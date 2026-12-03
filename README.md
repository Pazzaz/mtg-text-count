Program that counts amount of text on magic cards, for the purpose of resolving [a prediction market](https://manifold.markets/IsaacKing/will-ashiok-wicked-manipulators-rec).

# Usage
This program requires (compressed) the "All Cards" [bulk data file from Scryfall](https://scryfall.com/docs/api/bulk-data). Then just run:
```
cargo run --release -- [PATH_TO_FILE.jsonl.gz]
```

And the program should output:
```
Roiling Horror: 536
Ajani, Sleeper Agent: 534
Ashiok, Wicked Manipulator: 531
Curse of the Cabal: 528
Fungal Behemoth: 514
Yotia Declares War: 511
Tamiyo, Compleated Sage: 506
Detritivore: 502
Urza Assembles the Titans: 501
Nihilith: 500
```