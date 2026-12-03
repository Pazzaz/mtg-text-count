use std::{
    collections::BinaryHeap,
    env,
    fs::File,
    io::{BufRead, BufReader, IsTerminal, stdout},
    path::Path,
};

use flate2::read::GzDecoder;
use scryfall::{Card, set::SetType};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct TextData {
    length: usize,
    name: String,
    url: String,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let filename = args.get(1).expect("No filename");

    let p = Path::new(filename);
    let reader = BufReader::new(GzDecoder::new(File::open(p).expect("Could not open file")));

    let mut top_cards: BinaryHeap<TextData> = BinaryHeap::new();

    for line in reader.lines() {
        if let Ok(line) = line {
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(card) = serde_json::from_str::<Card>(&line) {
                if card.reprint
                    || [
                        SetType::Minigame,
                        SetType::Memorabilia,
                        SetType::Funny,
                        SetType::Token,
                    ]
                    .contains(&card.set_type)
                    || card.lang != "en"
                    || card.released_at < "2003-01-01".parse().unwrap()
                    || card.released_at > "2026-01-01".parse().unwrap()
                {
                    continue;
                }

                if let Some(faces) = card.card_faces {
                    for face in faces {
                        if let Some(text) = face.oracle_text {
                            top_cards.push(TextData {
                                length: text.len(),
                                name: face.name,
                                url: card.scryfall_uri.to_string(),
                            });
                        }
                    }
                } else if let Some(text) = card.oracle_text {
                    top_cards.push(TextData {
                        length: text.len(),
                        name: card.name,
                        url: card.scryfall_uri.to_string(),
                    });
                } else {
                    continue;
                };
            }
        }
    }

    print_longest_cards(top_cards);
}

fn print_longest_cards(mut cards: BinaryHeap<TextData>) {
    let mut printed = 0;
    let mut previous: Option<(usize, String)> = None;

    while printed < 10 {
        if let Some(TextData { length, name, url }) = cards.pop() {
            if let Some((l, n)) = &previous {
                if length == *l && &name == n {
                    continue;
                }
            }
            if stdout().is_terminal() {
                println!("{}: {}", as_link(&name, &url), length);
            } else {
                println!("{}: {}", name, length);
            }

            printed += 1;
            previous = Some((length, name));
        } else {
            break;
        }
    }
}

fn as_link(text: &str, url: &str) -> String {
    format!("\x1b]8;;{url}\x1b\\{text}\x1b]8;;\x1b\\")
}
