use crate::days::{Day, Debug, Example, IResult, Part};
use enum_ordinalize::Ordinalize;
use itertools::Itertools;
use nom::character::complete as character;
use nom::character::complete::newline;
use nom::combinator::map_opt;
use nom::multi::{count, separated_list1};
use nom::sequence::separated_pair;
use nom::Parser;
use nom_supreme::ParserExt;
use std::cmp::Ordering;
use std::fmt::Formatter;

pub struct Day07;

impl Day for Day07 {
    fn number(&self) -> u32 {
        7
    }

    fn part1(&self, example: Example, _debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let hands_bids = parse_hands_bids(&input).unwrap();
        let hands_scores = score_game(hands_bids, hand_cmp_key);
        hands_scores
            .into_iter()
            .map(|(_, score)| score)
            .sum::<usize>()
            .to_string()
    }

    fn part2(&self, example: Example, _debug: Debug) -> String {
        let input = self.read_file(Part::Part1, example);
        let hands_bids = parse_hands_bids(&input).unwrap();
        let hands_scores = score_game(hands_bids, hand_cmp_key_part2);
        hands_scores
            .into_iter()
            .map(|(_, score)| score)
            .sum::<usize>()
            .to_string()
    }
}

const CARDS_PER_HAND: usize = 5;
type Hand = [CardLabel; CARDS_PER_HAND];
struct Bid(u32);

#[derive(Debug, Hash, Ordinalize, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum CardLabel {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

#[derive(Debug, Hash, Ordinalize, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum HandType {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    FullHouse,
    FourOfAKind,
    FiveOfAKind,
}

impl CardLabel {
    pub fn to_char(self) -> char {
        match self {
            Self::Ace => 'A',
            Self::King => 'K',
            Self::Queen => 'Q',
            Self::Jack => 'J',
            Self::Ten => 'T',
            Self::Nine => '9',
            Self::Eight => '8',
            Self::Seven => '7',
            Self::Six => '6',
            Self::Five => '5',
            Self::Four => '4',
            Self::Three => '3',
            Self::Two => '2',
        }
    }

    pub fn from_char(c: char) -> Option<Self> {
        Some(match c {
            'A' => Self::Ace,
            'K' => Self::King,
            'Q' => Self::Queen,
            'J' => Self::Jack,
            'T' => Self::Ten,
            '9' => Self::Nine,
            '8' => Self::Eight,
            '7' => Self::Seven,
            '6' => Self::Six,
            '5' => Self::Five,
            '4' => Self::Four,
            '3' => Self::Three,
            '2' => Self::Two,
            _ => return None,
        })
    }
}

impl HandType {
    pub fn from_hand(hand: &Hand) -> Self {
        let counts = hand
            .iter()
            .counts()
            .values()
            .copied()
            .sorted_by(|x, y| y.cmp(x))
            .collect::<Vec<_>>();
        match counts[..] {
            [5, ..] => Self::FiveOfAKind,
            [4, ..] => Self::FourOfAKind,
            [3, 2, ..] => Self::FullHouse,
            [3, ..] => Self::ThreeOfAKind,
            [2, 2, ..] => Self::TwoPair,
            [2, ..] => Self::OnePair,
            _ => Self::HighCard,
        }
    }

    pub fn from_hand_part2(hand: &Hand) -> Self {
        let joker_count = hand.iter().filter(|c| matches!(c, CardLabel::Jack)).count();
        let counts = hand
            .iter()
            .filter(|c| !matches!(c, CardLabel::Jack))
            .counts()
            .values()
            .copied()
            .sorted_by(|x, y| y.cmp(x))
            .collect::<Vec<_>>();
        let Some(count1) = counts.first() else {
            return Self::FiveOfAKind;
        };
        if count1 + joker_count >= 5 {
            return Self::FiveOfAKind;
        }
        if count1 + joker_count >= 4 {
            return Self::FourOfAKind;
        }
        let count2 = counts
            .get(1)
            .expect("At least two non-joker cards if processed fewer than four cards already");
        if count1 + joker_count >= 3 {
            let num_remaining_jokers = count1 + joker_count - 3;
            return if count2 + num_remaining_jokers >= 2 {
                Self::FullHouse
            } else {
                Self::ThreeOfAKind
            };
        }
        if count1 + joker_count >= 2 {
            let num_remaining_jokers = count1 + joker_count - 2;
            return if count2 + num_remaining_jokers >= 2 {
                Self::TwoPair
            } else {
                Self::OnePair
            };
        }
        Self::HighCard
    }
}

fn score_game<F, C>(
    mut hands_bids: Vec<(Hand, Bid)>,
    hand_cmp_key_function: F,
) -> Vec<(Hand, usize)>
where
    F: Fn(&Hand) -> C,
    C: Ord,
{
    hands_bids.sort_unstable_by_key(|(hand, _)| hand_cmp_key_function(hand));
    hands_bids
        .into_iter()
        .enumerate()
        .map(|(index, (hand, bid))| {
            let rank = index + 1;
            let bid = bid.0 as usize;
            (hand, rank * bid)
        })
        .collect()
}

fn hand_cmp_key(hand: &Hand) -> impl Ord {
    (HandType::from_hand(hand), *hand)
}

fn hand_cmp_key_part2(hand: &Hand) -> impl Ord {
    (HandType::from_hand_part2(hand), CmpHandPart2(*hand))
}

#[derive(Debug, Hash, Eq, PartialEq)]
struct CmpHandPart2(Hand);

impl Ord for CmpHandPart2 {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| {
            let self_iter = self.0.iter().copied().map(CmpCardLabelPart2);
            let other_iter = other.0.iter().copied().map(CmpCardLabelPart2);
            self_iter.cmp(other_iter)
        })
    }
}

impl PartialOrd for CmpHandPart2 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Hash, Eq, PartialEq)]
struct CmpCardLabelPart2(CardLabel);

impl Ord for CmpCardLabelPart2 {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.0, other.0) {
            (CardLabel::Jack, CardLabel::Jack) => Ordering::Equal,
            (CardLabel::Jack, _) => Ordering::Less,
            (_, CardLabel::Jack) => Ordering::Greater,
            (_, _) => self.0.cmp(&other.0),
        }
    }
}

impl PartialOrd for CmpCardLabelPart2 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Display for CardLabel {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

fn parse_hands_bids(input: &str) -> Result<Vec<(Hand, Bid)>, String> {
    let (remaining, hands_bids) = hands_bids(input).map_err(|e| e.to_string())?;
    if !remaining.is_empty() {
        return Err(format!("Remaining unparsed input: \"{remaining}\""));
    }
    Ok(hands_bids)
}

fn hands_bids(i: &str) -> IResult<Vec<(Hand, Bid)>> {
    separated_list1(newline, hand_bid)
        .terminated(character::multispace0)
        .parse(i)
}

fn hand_bid(i: &str) -> IResult<(Hand, Bid)> {
    separated_pair(hand, character::space1, bid)(i)
}

fn hand(i: &str) -> IResult<Hand> {
    count(card_label, CARDS_PER_HAND)
        .map(|card_labels| {
            card_labels
                .try_into()
                .expect("Correct number of card labels")
        })
        .parse(i)
}

fn card_label(i: &str) -> IResult<CardLabel> {
    map_opt(character::anychar, CardLabel::from_char)(i)
}

fn bid(i: &str) -> IResult<Bid> {
    character::u32.map(Bid).parse(i)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_hand() {
        let hand_type = |s| HandType::from_hand(&hand(s));
        assert_eq!(HandType::OnePair, hand_type("32T3K"));
        assert_eq!(HandType::TwoPair, hand_type("KK677"));
        assert_eq!(HandType::TwoPair, hand_type("KTJJT"));
        assert_eq!(HandType::ThreeOfAKind, hand_type("T55J5"));
        assert_eq!(HandType::ThreeOfAKind, hand_type("QQQJA"));
    }

    #[test]
    fn test_score_game() {
        let input = Day07.read_file(Part::Part1, Example::Example);
        let hands_bids = parse_hands_bids(&input).unwrap();
        let actual = score_game(hands_bids, hand_cmp_key);
        #[allow(clippy::identity_op)]
        let expected = vec![
            (hand("32T3K"), 765 * 1),
            (hand("KTJJT"), 220 * 2),
            (hand("KK677"), 28 * 3),
            (hand("T55J5"), 684 * 4),
            (hand("QQQJA"), 483 * 5),
        ];
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_examples_part1() {
        assert_eq!("6440", Day07.part1(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part1() {
        assert_eq!("248396258", Day07.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    fn test_score_game_part2() {
        let input = Day07.read_file(Part::Part1, Example::Example);
        let hands_bids = parse_hands_bids(&input).unwrap();
        let actual = score_game(hands_bids, hand_cmp_key_part2);
        #[allow(clippy::identity_op)]
        let expected = vec![
            (hand("32T3K"), 765 * 1),
            (hand("KK677"), 28 * 2),
            (hand("T55J5"), 684 * 3),
            (hand("QQQJA"), 483 * 4),
            (hand("KTJJT"), 220 * 5),
        ];
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_examples_part2() {
        assert_eq!("5905", Day07.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part2() {
        assert_eq!("246436046", Day07.part2(Example::Real, Debug::NotDebug));
    }

    fn hand(string: &str) -> Hand {
        string
            .chars()
            .map(|c| CardLabel::from_char(c).unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }
}
