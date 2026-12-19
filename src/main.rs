use colored::Colorize;
use rand::{random_bool, random_range};
use std::{
    env,
    error::Error,
    fmt,
    io::{self, Write},
};

#[derive(Debug)]
enum InvalidArgError {
    NoArgument,
    NonNumberArgument,
    NonPositiveIntArgument,
}

#[derive(Debug, PartialEq)]
enum PlayerAction {
    Hit,
    Stand,
    Double,
}

#[derive(Debug, PartialEq)]
enum RoundState {
    // The round is still going - the player is still hitting
    Ongoing,

    // Player stood - no other players to wait for, so we proceed to the showdown
    PlayerStand,

    // Player hit and went above 21
    PlayerBust,

    // Player has a blackjack, instant win
    PlayerBlackjack,

    // House has a blackjack, instant loss
    HouseBlackjack,

    // Both the player and the house have a blackjack, so the player gets the wager back
    BothBlackjack,

    // The player's sum was higher than the house's
    PlayerWin,

    // The house's sum was higher than the player's
    HouseWin,

    // While dealing cards up until 17, the house went abouve 21
    HouseBust,

    // Both the player and the house have the same hand sum
    Push,

    // The round is over
    Over,
}

#[derive(Debug, PartialEq)]
enum GameEndType {
    PlayerBankrupt,
    PlayerQuit,
}

/// These mean whether the round's outcome was favorable for the player.
#[derive(Debug, PartialEq)]
enum GameEndPolarity {
    Positive,
    Negative,
    Neutral,
}

#[derive(Debug, PartialEq, Clone)]
enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

#[derive(Debug, PartialEq, Clone)]
struct Card {
    suit: Suit,
    rank: u8,
}

/// Stores the statistics of a game.
struct GameStats {
    round_count: i32,
    win_count: i32,
    loss_count: i32,
    push_count: i32,
    money_won: u128,
    money_lost: u128,
}

/// Returns whether the command-line argument provided by the player as the bankroll was valid.
fn validate_bankroll_argument(args: Vec<String>) -> Result<u128, InvalidArgError> {
    if args.len() < 2 {
        return Err(InvalidArgError::NoArgument);
    }

    let bankroll: u128;
    match args[1].trim().parse::<u128>() {
        Err(_) => {
            return Err(InvalidArgError::NonNumberArgument);
        }
        Ok(num) => {
            if num <= 0 {
                return Err(InvalidArgError::NonPositiveIntArgument);
            } else {
                bankroll = num;
                return Ok(bankroll);
            }
        }
    }
}

/// Deals two cards into the given hand after emptying it.
fn deal_new_hand(hand: &mut Vec<Card>, used_cards: &mut Vec<Card>) {
    hand.clear();
    used_cards.clear();

    let new_card_1 = generate_card(used_cards);
    let new_card_2 = generate_card(used_cards);

    hand.push(new_card_1);
    hand.push(new_card_2);
}

/// Returns a card with a random suit and rank.
fn generate_card(used_cards: &mut Vec<Card>) -> Card {
    let mut new_card: Card;

    loop {
        new_card = Card {
            rank: random_range(1..=13),
            suit: get_random_suit(),
        };
        if !used_cards.contains(&new_card) {
            used_cards.push(new_card.clone());
            break;
        }
    }

    new_card
}

/// Returns the sum of the cards in the hand.
fn get_hand_sum(hand: &Vec<Card>) -> u8 {
    let mut sum: u8 = 0;
    let mut has_ace: bool = false;

    for card in hand.iter() {
        sum += evaluate_card(card);
        if card.rank == 1 {
            has_ace = true;
        }
    }

    // If there's an ace in the hand, and it would bust, then flip that ace
    // to only be worth 1. This will only work on a single ace - if it still
    // busts, that should be checked and handled wherever this function is used.
    if sum > 21 && has_ace {
        sum -= 10;
    }

    sum
}

/// Returns the true value of a given card. All face cards evaluate to 10, and aces evaluate to 11 by default.
fn evaluate_card(card: &Card) -> u8 {
    match card.rank {
        1 => 11,
        11 | 12 | 13 => 10,
        _ => card.rank,
    }
}

/// Returns a random suit.
fn get_random_suit() -> Suit {
    match random_range(0..=3) {
        0 => Suit::Clubs,
        1 => Suit::Diamonds,
        2 => Suit::Hearts,
        _ => Suit::Spades,
    }
}

/// Returns the number or letter for the given rank (A for aces, J, Q and K for face cards).
fn render_rank(rank: u8) -> String {
    return match rank {
        1 => String::from("A"),
        11 => String::from("J"),
        12 => String::from("Q"),
        13 => String::from("K"),
        _ => format!("{rank}"),
    };
}

/// Returns a formatted sequence of the provided hand, optionally with the cards at the provided indices being hidden.
fn render_hand(hand: &Vec<Card>, hidden_indices: Option<Vec<usize>>) -> String {
    let mut sum: u8 = get_hand_sum(hand);

    let hidden_indices: Vec<usize> = match hidden_indices {
        Some(v) => v,
        None => Vec::new(),
    };

    let mut rendered_cards: Vec<String> = Vec::new();
    for (i, card) in hand.iter().enumerate() {
        if hidden_indices.contains(&i) {
            rendered_cards.push(format!("{}", "??".magenta()));
            sum -= evaluate_card(&hand[i]);
        } else {
            rendered_cards.push(card.render(false));
        }
    }

    format!(
        "{} {}",
        rendered_cards.join(", "),
        format!(
            "({sum}{})",
            if !hidden_indices.is_empty() { "?" } else { "" }
        )
        .dimmed()
    )
}

/// Shorthand for rendering the display of the currency.
fn render_currency(amount: u128) -> String {
    format!(
        "{}",
        format!("{} Doubloons", separate_by_comma(amount))
            .cyan()
            .bold()
    )
}

/// Returns a String from the given number, separated by commas for readability.
fn separate_by_comma(number: u128) -> String {
    let reversed_number_string: String = number.to_string().chars().rev().collect::<String>();
    let mut number_groups: Vec<String> = vec![];

    // Add all possible groups of 3 first
    for i in 0..reversed_number_string.len() {
        if (i + 1) % 3 == 0 {
            number_groups.push(reversed_number_string[i - 2..=i].to_owned());
        }
    }

    // Then add the remainder
    if reversed_number_string.len() % 3 != 0 {
        number_groups.push(
            reversed_number_string[number_groups.len() * 3..reversed_number_string.len()]
                .to_owned(),
        );
    }

    // Return the number groups reversed, joined by commas
    number_groups.join(",").chars().rev().collect::<String>()
}

/// Takes action input from the player for the current round, and returns the corresponding PlayerAction if it was valid and None otherwise.
fn take_action_input(is_eligible_for_double: bool) -> Option<PlayerAction> {
    let mut input = String::new();
    let mut is_input_valid: bool = false;

    let input_prompt: String = if is_eligible_for_double {
        "Enter action [h/s/d]: ".to_owned()
    } else {
        format!("Enter action [h/s/{}]: ", "d".red().dimmed())
    };

    while !is_input_valid {
        print!("{}", input_prompt);
        io::stdout().flush().unwrap();

        input.clear();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input!");

        input = String::from(input.trim().to_ascii_lowercase());
        is_input_valid = input != "" && "hsd".contains(input.as_str());

        // Account for doubling eligibility
        if input == "d" && !is_eligible_for_double {
            is_input_valid = false;
        }

        // Color the invalid input red
        if !is_input_valid {
            println!(
                "{}{}{}",
                term_cursor::Goto(0, term_cursor::get_pos().unwrap().1 - 1),
                input_prompt,
                input.red()
            );

            if !is_eligible_for_double {
                println!(
                    "{}",
                    "You're no longer eligible for doubling in this round!".red()
                );
            }
        }
    }

    match input.as_str() {
        "h" => Some(PlayerAction::Hit),
        "s" => Some(PlayerAction::Stand),
        "d" => Some(PlayerAction::Double),
        _ => None,
    }
}

/// Takes wager input from the player for the current round, and returns the wager. It harasses the player until they enter a valid wager.
fn take_wager_input(balance: u128) -> u128 {
    let mut wager: u128 = 0;
    let mut is_wager_valid: bool = false;
    let mut input: String = String::new();

    while !is_wager_valid {
        print!("Wager: ");
        io::stdout().flush().unwrap();

        input.clear();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input!");

        wager = match input.trim().parse() {
            Ok(w) => w,
            Err(_) => 0,
        };

        is_wager_valid = wager <= balance && wager > 0;

        if !is_wager_valid {
            print!(
                "{}Wager: {}",
                term_cursor::Goto(0, term_cursor::get_pos().unwrap().1 - 1),
                input.red()
            );
        }
    }

    wager
}

/// Waits for the player to press enter to continue.
fn await_enter() {
    print!("{}", "Press [ENTER] to continue...".white().dimmed());
    io::stdout().flush().unwrap();
    let mut press_enter_input = String::new();
    io::stdin().read_line(&mut press_enter_input).unwrap();
}

/// Shorthand for clearing the screen.
fn clear_screen() {
    clearscreen::clear().unwrap();
}

/// Shorthand for rendering and printing both the player and house hands.
fn print_both_hands(player_hand: &Vec<Card>, house_hand: &Vec<Card>, house_hole_card_hidden: bool) {
    // Tomfoolery
    let house_name = if random_bool(0.05) {
        "House M.D."
    } else {
        "House"
    };

    // Display hands
    println!("Your hand: {}", render_hand(&player_hand, None));
    println!(
        "{}'s hand: {}\n",
        house_name,
        render_hand(
            &house_hand,
            if house_hole_card_hidden {
                Some(vec![1])
            } else {
                None
            }
        )
    );
}

/// Prints the round end screen based on the round state and wager.
fn print_round_end_screen(
    round_state: &RoundState,
    current_wager: u128,
    player_hand: &Vec<Card>,
    house_hand: &Vec<Card>,
) {
    let mut title_text: String;
    let body_text: String;
    let polarity: GameEndPolarity;

    // Tower of death
    match round_state {
        // Handle blackjacks first
        RoundState::PlayerBlackjack => {
            title_text = "You have a blackjack!".to_owned();
            polarity = GameEndPolarity::Positive;
        }
        RoundState::HouseBlackjack => {
            title_text = "The house has a blackjack!".to_owned();
            polarity = GameEndPolarity::Negative;
        }
        RoundState::BothBlackjack => {
            title_text = "It's a push! Both you and the house have blackjacks.".to_owned();
            polarity = GameEndPolarity::Neutral;
        }

        // Normal cases
        RoundState::PlayerBust => {
            title_text = "You busted! Your hand's sum went over 21.".to_owned();
            polarity = GameEndPolarity::Negative;
        }
        RoundState::PlayerWin => {
            title_text = "You won! Your hand's sum is greater than the house's.".to_owned();
            polarity = GameEndPolarity::Positive;
        }
        RoundState::HouseWin => {
            title_text = "You lost! Your hand's sum is less than the house's.".to_owned();
            polarity = GameEndPolarity::Negative;
        }
        RoundState::HouseBust => {
            title_text = "The house busted! Their hand's sum went over 21.".to_owned();
            polarity = GameEndPolarity::Positive;
        }
        RoundState::Push => {
            title_text =
                "It's a push! The sums of your hand and the house's hand are equal.".to_owned();
            polarity = GameEndPolarity::Neutral;
        }

        // Catastrophic failure that shouldn't happen
        _ => {
            dbg!(&round_state);
            panic!("print_round_end_screen() was called with the wrong round state! See above.");
        }
    }

    // All caps and bold formatting (this has to go BEFORE the coloring)
    title_text = format!("{}", title_text.to_uppercase().bold());

    // Title text coloring based on polarity & set body texts
    match polarity {
        GameEndPolarity::Positive => {
            title_text = format!("{}", title_text.green());
            body_text = format!(
                "You won {}, getting back double your wager!",
                render_currency(current_wager)
            );
        }
        GameEndPolarity::Negative => {
            title_text = format!("{}", title_text.red());
            body_text = format!("You lost your wager of {}.", render_currency(current_wager));
        }
        GameEndPolarity::Neutral => {
            title_text = format!("{}", title_text.yellow());
            body_text = format!(
                "You got back your wager of {}.",
                render_currency(current_wager)
            );
        }
    }

    // Print the output
    println!("{}", title_text);
    println!("{}", body_text);
    println!();
    print_both_hands(&player_hand, &house_hand, false);
}

impl Card {
    fn render(&self, hidden: bool) -> String {
        if hidden {
            return format!("{}", "??".magenta());
        }

        let uncolored: String = format!("{} {}", self.suit.symbol(), render_rank(self.rank));

        match &self.suit {
            Suit::Diamonds | Suit::Hearts => return format!("{}", uncolored.red()),
            Suit::Clubs | Suit::Spades => return format!("{}", uncolored.blue()),
        }
    }
}

impl Suit {
    fn symbol(&self) -> &str {
        match &self {
            Suit::Clubs => "♣",
            Suit::Diamonds => "♦",
            Suit::Hearts => "♥",
            Suit::Spades => "♠",
        }
    }
}

impl Error for InvalidArgError {}
impl fmt::Display for InvalidArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidArgError::NoArgument => {
                write!(f, "No argument was provided as the bankroll!")
            }
            InvalidArgError::NonNumberArgument => {
                write!(f, "The argument provided as the bankroll was not a number!")
            }
            InvalidArgError::NonPositiveIntArgument => {
                write!(
                    f,
                    "The argument provided as the bankroll was not a positive integer!"
                )
            }
        }
    }
}

fn main() {
    let mut banner: String = String::from(
        "
   .------..------..------..------..------.     .------..------..------..------..------.
   |W.--. ||H.--. ||I.--. ||T.--. ||E.--. |.-.  |Q.--. ||U.--. ||E.--. ||E.--. ||N.--. |
   | :/\\: || :/\\: || (\\/) || :/\\: || (\\/) ((5)) | (\\/) || (\\/) || (\\/) || (\\/) || :(): |
   | :\\/: || (__) || :\\/: || (__) || :\\/: |'-.-.| :\\/: || :\\/: || :\\/: || :\\/: || ()() |
   | '--'W|| '--'H|| '--'I|| '--'T|| '--'E| ((1)) '--'Q|| '--'U|| '--'E|| '--'E|| '--'N|
   `------'`------'`------'`------'`------'  '-'`------'`------'`------'`------'`------'
    ",
    );

    for letter in "WHITEQUN".chars() {
        banner = banner.replace(
            letter,
            format!("{}", letter.to_string().magenta().bold()).as_str(),
        );
    }

    let args: Vec<String> = env::args().collect();

    // Validate argument input
    let bankroll: u128;
    match validate_bankroll_argument(args) {
        Ok(bet) => bankroll = bet,
        Err(e) => {
            println!("{}", e.to_string().red());
            return;
        }
    }

    // Initial variables
    let mut player_hand: Vec<Card> = Vec::new();
    let mut house_hand: Vec<Card> = Vec::new();
    let mut used_cards: Vec<Card> = Vec::new();

    let mut balance: u128 = bankroll;
    let mut current_wager: u128;

    let mut round_state: RoundState;
    let mut game_end_type: Option<GameEndType> = None;

    let mut game_stats: GameStats = GameStats {
        round_count: 0,
        win_count: 0,
        loss_count: 0,
        push_count: 0,
        money_won: 0,
        money_lost: 0,
    };

    // Welcome
    clear_screen();
    println!("{}", banner);

    println!("{}{}{}", "Welcome to ", "WHITE QUEEN".magenta().bold(), "!");
    println!("Your bankroll is {}.\n", render_currency(bankroll),);

    await_enter();

    // Game loop (until exit)
    'game_ongoing: while game_end_type == None {
        // Reset round state
        round_state = RoundState::Ongoing;

        // Update round count stat
        game_stats.round_count += 1;

        // Clear & title
        clear_screen();
        println!("{}", banner);
        println!("{}", "NEW ROUND".magenta().bold());

        // Print balance
        println!("Balance: {}", render_currency(balance));

        // Take wager input
        current_wager = take_wager_input(balance);
        balance = balance.saturating_sub(current_wager);

        // Deal hands
        deal_new_hand(&mut player_hand, &mut used_cards);
        deal_new_hand(&mut house_hand, &mut used_cards);

        // Update round state for player/house/both blackjack
        match (get_hand_sum(&player_hand), get_hand_sum(&house_hand)) {
            (21, 21) => round_state = RoundState::BothBlackjack,
            (21, _) => round_state = RoundState::PlayerBlackjack,
            (_, 21) => round_state = RoundState::HouseBlackjack,
            _ => (),
        }

        // Handle player blackjack, house blackjack, and push
        if vec![
            RoundState::PlayerBlackjack,
            RoundState::HouseBlackjack,
            RoundState::BothBlackjack,
        ]
        .contains(&round_state)
        {
            // Clear & title
            clear_screen();
            println!("{}", banner);

            // Print blackjack end screen
            print_round_end_screen(&round_state, current_wager, &player_hand, &house_hand);

            // Update win/loss/push game stats
            match round_state {
                RoundState::PlayerBlackjack => {
                    game_stats.win_count += 1;
                    game_stats.money_won += current_wager
                }
                RoundState::HouseBlackjack => {
                    game_stats.loss_count += 1;
                    game_stats.money_lost += current_wager
                }
                RoundState::BothBlackjack => game_stats.push_count += 1,
                _ => (), // Shouldn't happen
            }

            round_state = RoundState::Over;
        }

        let mut is_eligible_for_double: bool = true;
        let mut has_doubled: bool = false;

        // Hitting loop (round loop)
        'round_ongoing: while round_state == RoundState::Ongoing && !has_doubled {
            // Clear & title
            clear_screen();
            println!("{}", banner);

            // Display balance & wager
            println!("{}", "NEW ROUND".magenta().bold());
            println!(
                "Balance: {}",
                format!("{} Doubloons", balance).cyan().bold(),
            );

            println!(
                "Wager: {}\n",
                format!("{} Doubloons", separate_by_comma(current_wager))
                    .yellow()
                    .bold(),
            );

            print_both_hands(&player_hand, &house_hand, true);

            // Take input
            match take_action_input(is_eligible_for_double) {
                Some(PlayerAction::Hit) => {
                    player_hand.push(generate_card(&mut used_cards));
                    is_eligible_for_double = false;

                    if get_hand_sum(&player_hand) <= 21 {
                        continue 'round_ongoing;
                    }
                }
                Some(PlayerAction::Stand) => {
                    round_state = RoundState::PlayerStand;
                }
                Some(PlayerAction::Double) => {
                    if balance >= current_wager {
                        balance = balance.saturating_sub(current_wager);
                        current_wager *= 2;

                        player_hand.push(generate_card(&mut used_cards));
                        has_doubled = true;
                    } else {
                        println!("\n{}", "You can't afford to double!".red());
                        await_enter();

                        continue 'round_ongoing;
                    }
                }
                _ => (),
            }

            // Check for bust
            if get_hand_sum(&player_hand) > 21 {
                round_state = RoundState::PlayerBust;
                game_stats.loss_count += 1;
                game_stats.money_lost += current_wager;
            }

            // Showdown
            clear_screen();
            println!("{}", banner);

            // Update round state for showdown (player bust is already handled at the hit action)
            if round_state != RoundState::PlayerBust {
                // Deal the remaining cards for the house
                while get_hand_sum(&house_hand) <= 17 {
                    house_hand.push(generate_card(&mut used_cards));
                }

                let player_hand_sum: u8 = get_hand_sum(&player_hand);
                let house_hand_sum: u8 = get_hand_sum(&house_hand);

                if house_hand_sum > 21 {
                    round_state = RoundState::HouseBust;
                    game_stats.win_count += 1;
                    game_stats.money_won += current_wager;
                } else if player_hand_sum == house_hand_sum {
                    round_state = RoundState::Push;
                    game_stats.push_count += 1;
                } else if player_hand_sum > house_hand_sum {
                    round_state = RoundState::PlayerWin;
                    game_stats.win_count += 1;
                    game_stats.money_won += current_wager;
                } else if player_hand_sum < house_hand_sum {
                    round_state = RoundState::HouseWin;
                    game_stats.loss_count += 1;
                    game_stats.money_lost += current_wager;
                }
            }

            // Update the player's balance according to the round's outcome (payout).
            // Only the PlayerWin, HouseBust and Push variants need to be handled,
            // since the wager is already deducted when it's entered. Therefore,
            // when it's a push, the player gets their wager back, and if they win
            // (either by having a greater sum than the house, or the house busting),
            // they get back its double.
            match round_state {
                RoundState::PlayerWin | RoundState::HouseBust => balance += current_wager * 2,
                RoundState::Push => balance += current_wager,
                _ => (),
            }

            print_round_end_screen(&round_state, current_wager, &player_hand, &house_hand);

            round_state = RoundState::Over;

            if balance == 0 {
                game_end_type = Some(GameEndType::PlayerBankrupt);
                await_enter();
            }
        }

        // Prompt for new round
        if round_state == RoundState::Over && game_end_type == None {
            let mut another_round_input: String = String::new();

            'another_round_loop: while another_round_input != "y" && another_round_input != "n" {
                print!("{}", "Another round? [Y/n]: ".white().dimmed());
                io::stdout().flush().unwrap();

                another_round_input.clear();
                io::stdin()
                    .read_line(&mut another_round_input)
                    .expect("Failed to read input!");

                another_round_input = String::from(another_round_input.trim().to_lowercase());
                match another_round_input.as_str() {
                    "y" | "" => {
                        // No need to reset the round state to ongoing, as it's already reset at the top of the loop
                        break 'another_round_loop;
                    }
                    "n" => {
                        game_end_type = Some(GameEndType::PlayerQuit);
                        break 'game_ongoing;
                    }
                    _ => (),
                };
            }
        }
    }

    // End screen
    clear_screen();
    println!("{}", banner);

    match game_end_type {
        Some(GameEndType::PlayerQuit) => {
            println!("{}", "SEE YOU! THANKS FOR PLAYING!".magenta().bold());
        }
        Some(GameEndType::PlayerBankrupt) => {
            println!("{}", "GAME OVER! YOU'VE GONE BANKRUPT!".red().bold());
        }
        None => (), // This shouldn't happen
    }

    // Stats
    println!(
        "You've played {}.",
        format!("{} rounds", game_stats.round_count).cyan().bold()
    );
    println!();

    println!(
        "You've won {} times.",
        format!("{}", game_stats.win_count).green().bold()
    );
    println!(
        "The house has won {} times.",
        format!("{}", game_stats.loss_count).red().bold()
    );
    println!(
        "It was a push {} times.",
        format!("{}", game_stats.push_count).yellow().bold()
    );
    println!();

    println!(
        "You've won {}.",
        format!("{} Doubloons", separate_by_comma(game_stats.money_won))
            .green()
            .bold()
    );
    println!(
        "You've lost {}.",
        format!("{} Doubloons", separate_by_comma(game_stats.money_lost))
            .red()
            .bold()
    );
    println!();

    println!("Your bankroll was {}.", render_currency(bankroll));
    println!("You've ended with {}.", render_currency(balance));

    println!();
    await_enter();
}
