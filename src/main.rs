//! A choice-based fantasy RPG where player choices affect health, treasure, and the ending.
//! Demonstrates Rust concepts: variables, expressions, conditionals, loops, functions,
//! ownership/references, Vec, HashMap, struct, and impl.
//!
//! HOW THE CODE IS ORGANIZED:
//! 1. Data structures (Player, Choice, Scene) - define what our game "things" look like
//! 2. impl Player - methods that modify or read player data
//! 3. build_story() - creates all scenes and stores them in a HashMap for quick lookup
//! 4. display_scene, get_player_choice, apply_choice - helper functions for each game step
//! 5. game_loop - the main loop that runs until the player reaches an ending
//! 6. main - starts the program and handles play-again

// =============================================================================
// =============================================================================
//
//  INTRO & DEMO
//  Run: cargo run | Play one path (Start → Cave → Grab treasure)
//
//  DATA STRUCTURES  >>>  Lines 60–117  <<<
//  • Player struct (60–65): health, treasure, inventory Vec
//  • impl Player (67–102): new, take_damage, add_treasure, add_item, is_alive
//  • Choice struct (104–110): text, next_scene, effects
//  • Scene struct (113–118): description, choices Vec, is_ending
//
//  RUST CONCEPTS  >>>  Lines 128–257  <<<
//  • HashMap (128): scene lookup by ID
//  • Vec (63, 139): inventory, choices
//  • Borrowing & and &mut (259, 297, 338)
//  • Option (109): Some/None for items
//  • loop and break (343, 353, 367)
//
//  FLOW & FUNCTIONS  >>>  Lines 128–371  <<<
//  • build_story (128–251): creates all scenes
//  • display_scene (259): show scene + choices
//  • get_player_choice (275): read input, validate
//  • apply_choice (297): update health, treasure, inventory
//  • get_ending_message (316): pick ending text
//  • game_loop (338–371): main loop until ending
//
// =============================================================================
// =============================================================================

use std::collections::HashMap;  // HashMap lets us look up scenes by ID (e.g. "cave" -> Scene)
use std::io::{self, Write};     // Write is needed for flush() so prompts appear immediately

// =============================================================================
//  DATA STRUCTURES (Lines 60–117)
//  Point here: Player, Choice, Scene structs | impl Player with &self vs &mut self
// =============================================================================

/// Represents the player's mutable game state (health, treasure, inventory).
/// We use a struct to group related data together (like a simple "object").
struct Player {
    health: i32,
    treasure: i32,
    inventory: Vec<String>,
}

// impl = "implementation" - we attach methods (functions) to the Player struct
impl Player {
    /// Creates a new Player with default starting values.
    /// Self means "this type" (Player). Called with Player::new()
    fn new() -> Self {
        Player {
            health: 100,
            treasure: 0,
            inventory: Vec::new(),  // Vec::new() creates an empty vector
        }
    }

    /// Reduces the player's health by the given amount.
    /// &mut self = "borrow self mutably" - we need to CHANGE player data, so we use &mut
    fn take_damage(&mut self, amount: i32) {
        self.health -= amount;
    }

    /// Adds treasure to the player's total.
    fn add_treasure(&mut self, amount: i32) {
        self.treasure += amount;
    }

    /// Adds an item to the player's inventory (Vec).
    /// .push() adds an item to the end of the Vec
    fn add_item(&mut self, item: String) {
        self.inventory.push(item);
    }

    /// Returns true if the player's health is above zero.
    /// &self = "borrow self" (read-only) - we don't change anything, so no &mut needed
    fn is_alive(&self) -> bool {
        self.health > 0
    }
}

/// Represents a single choice option within a scene.
/// Each choice has text to show, where it leads (next_scene), and what it does to the player.
struct Choice {
    text: String,
    next_scene: String,       // Scene ID to jump to (e.g. "cave", "treasure")
    health_change: i32,      // Negative = damage, positive = healing
    treasure_change: i32,
    item: Option<String>,    // Option = "maybe there's an item, maybe not" (like null but safer)
}

/// Represents a story node - one "room" or moment in the story.
struct Scene {
    id: String,
    description: String,
    choices: Vec<Choice>,    // List of choices the player can make
    is_ending: bool,        // If true, this scene ends the game (no more choices)
}

// =============================================================================
//  RUST CONCEPTS - HashMap, Vec (Lines 128–257)
//  Point here: HashMap for scenes | vec! macro | Option Some/None
// =============================================================================

/// Builds and returns the complete story as a HashMap of scene IDs to Scene structs.
/// HashMap = key-value lookup. We use scene ID (e.g. "cave") as the key to quickly
/// find the corresponding Scene. Much faster than searching through a list!
fn build_story() -> HashMap<String, Scene> {
    let mut story = HashMap::new();  // mut = mutable, to add scenes to HashMap

    // Each story.insert(key, value) adds a scene. The key is the scene ID I'll use
    // later to look up where to go (e.g. when choice.next_scene is "cave")
    // Start scene: You stand at a crossroads. A dark cave looms to the left, and a winding forest path beckons to the right.
    story.insert(
        "start".to_string(),
        Scene {
            id: "start".to_string(),
            description: "You stand at a crossroads. A dark cave looms to the left, \
                         and a winding forest path beckons to the right.".to_string(),
            // vec![] macro creates a Vec. Each Choice has text, next_scene, health_change, treasure_change, and item.
            // Each Choice has text, next_scene, health_change, treasure_change, and item.
            choices: vec![
                Choice {
                    text: "Enter the cave".to_string(),
                    next_scene: "cave".to_string(),
                    health_change: 0,
                    treasure_change: 0,
                    item: None,
                },
                Choice {
                    text: "Take the forest path".to_string(),
                    next_scene: "forest".to_string(),
                    health_change: 0,
                    treasure_change: 0,
                    item: None,
                },
            ],
            is_ending: false,
        },
    );

    // Cave scene: Inside the cave, you see a glittering treasure chest and a suspicious pressure plate on the floor.
    story.insert(
        "cave".to_string(),
        Scene {
            id: "cave".to_string(),
            description: "Inside the cave, you see a glittering treasure chest and \
                         a suspicious pressure plate on the floor.".to_string(),
            choices: vec![
                Choice {
                    text: "Grab the treasure quickly".to_string(),
                    next_scene: "treasure".to_string(),
                    health_change: -10,
                    treasure_change: 50,
                    item: Some("Golden Amulet".to_string()),
                },
                Choice {
                    text: "Carefully avoid the pressure plate".to_string(),
                    next_scene: "trap".to_string(),
                    health_change: -30,
                    treasure_change: 0,
                    item: None,
                },
            ],
            is_ending: false,
        },
    );

    // Forest scene: A beast blocks the path ahead. You can fight or try to sneak past.
    story.insert(
        "forest".to_string(),
        Scene {
            id: "forest".to_string(),
            description: "A beast blocks the path ahead. You can fight or try to sneak past.".to_string(),
            choices: vec![
                Choice {
                    text: "Fight the beast".to_string(),
                    next_scene: "beast".to_string(),
                    health_change: -40,
                    treasure_change: 25,
                    item: Some("Beast Fang".to_string()),
                },
                Choice {
                    text: "Sneak past quietly".to_string(),
                    next_scene: "treasure".to_string(),
                    health_change: 0,
                    treasure_change: 30,
                    item: None,
                },
            ],
            is_ending: false,
        },
    );

    // Treasure room: You've reached the treasure room! The adventure ends here.
    story.insert(
        "treasure".to_string(),
        Scene {
            id: "treasure".to_string(),
            description: "You've reached the treasure room! The adventure ends here.".to_string(),
            choices: vec![],
            is_ending: true,
        },
    );

    // Trap ending: The trap triggered anyway! You barely escape with your life.
    story.insert(
        "trap".to_string(),
        Scene {
            id: "trap".to_string(),
            description: "The trap triggered anyway! You barely escape with your life.".to_string(),
            choices: vec![],
            is_ending: true,
        },
    );

    // Beast ending: You defeated the beast and claimed its hoard!
    story.insert(
        "beast".to_string(),
        Scene {
            id: "beast".to_string(),
            description: "You defeated the beast and claimed its hoard!".to_string(),
            choices: vec![],
            is_ending: true,
        },
    );

    story
}

// =============================================================================
//  FLOW & FUNCTIONS (Lines 259–371)
//  Point here: display_scene, get_player_choice, apply_choice, game_loop
// =============================================================================

/// Displays the current scene description and available choices to the player.
/// &Scene and &Player = borrow these - we read them but don't take ownership.
/// Using & avoids copying the whole struct; Rust prefers borrowing over copying.
fn display_scene(scene: &Scene, player: &Player) {
    println!("\n--- {} ---", scene.id.to_uppercase());
    println!("{}", scene.description);
    println!("\n[Health: {} | Treasure: {}]", player.health, player.treasure);
    if !player.inventory.is_empty() {
        println!("Inventory: {:?}", player.inventory);  // debug format, good for Vec
    }
    // .iter() loops over choices, .enumerate() gives us (index, item) so we can number them 1, 2, 3...
    for (i, choice) in scene.choices.iter().enumerate() {
        println!("  {}. {}", i + 1, choice.text);  // choices show as 1, 2, 3 not 0, 1, 2
    }
}

/// Reads player input from stdin and returns the choice index, or None if invalid.
/// Option<usize> = maybe there's a number, maybe there isn't - we use Some(n) for valid, None for invalid.
/// In this case always return Some (valid) because loop until they enter something valid.
fn get_player_choice(scene: &Scene) -> Option<usize> {
    loop {
        // print! doesn't flush automatically; flush() forces output to show before wait for input
        print!("\nEnter your choice (1-{}): ", scene.choices.len());
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();  // mut = modify it when read_line writes into it
        io::stdin()
            .read_line(&mut input)  // read_line appends to our string
            .expect("Failed to read line");  // .expect() = panic with message if error

        let trimmed = input.trim();  // remove whitespace and newline
        // match on Result: parse() returns Ok(number) or Err. We also check the number is in range.
        match trimmed.parse::<usize>() {
            Ok(n) if n >= 1 && n <= scene.choices.len() => return Some(n - 1),  // convert 1-based to 0-based index
            _ => println!("Invalid choice. Please enter a number between 1 and {}.", scene.choices.len()),
        }
    }
}

/// Applies the chosen option's effects to the player (health, treasure, item).
/// &mut Player = we need to MODIFY the player, so we borrow mutably.
fn apply_choice(player: &mut Player, choice: &Choice) {
    // health_change is stored as negative for damage (e.g. -10). take_damage expects positive, so negate: -(-10) = 10 damage applied.
    // so we negate: -(-10) = 10 damage applied.
    if choice.health_change != 0 {
        player.take_damage(-choice.health_change);
    }
    if choice.treasure_change != 0 {
        player.add_treasure(choice.treasure_change);
    }
    // if let = if this Option is Some, extract the value and run this block
    // ref item = borrow the inner String; we clone it because add_item needs to own a String
    if let Some(ref item) = choice.item {
        player.add_item(item.clone());
    }
}

/// Determines the ending message based on player state and the scene reached.
/// match = Rust's switch statement - check which scene_id we ended on and return the right message.
/// The last arm (_) is the "catch-all" for any scene we didn't explicitly handle.
fn get_ending_message(player: &Player, scene_id: &str) -> String {
    if !player.is_alive() {
        return "You have fallen. Game Over.".to_string();
    }
    match scene_id {
        "treasure" => {
            // Different message based on how much treasure they collected (expression - no semicolon = return value)
            if player.treasure >= 50 {
                "Hero's Victory! You escaped with great riches.".to_string()
            } else {
                "Survivor! You made it out, but with modest gains.".to_string()
            }
        }
        "beast" => "Victory! You defeated the beast and claimed its treasure.".to_string(),
        "trap" => "Narrow escape! You survived the trap but lost the treasure.".to_string(),
        _ => "The adventure ends.".to_string(),  // _ = "anything else"
    }
}

/// Main game loop: displays scenes, gets choices, applies effects, and navigates until an ending.
/// loop = infinite loop - we break out when we hit an ending or death.
/// &HashMap = we borrow the story (read-only); we never need to change the story data.
fn game_loop(story: &HashMap<String, Scene>) {
    let mut player = Player::new();
    let mut current_scene_id = "start".to_string();  // We track where we are by scene ID

    loop {
        // .get() returns Option<&Scene> - Some if found, None if not. expect() panics if None.
        let scene = story
            .get(&current_scene_id)
            .expect("Scene not found in story");

        display_scene(scene, &player);

        // Ending scenes have no choices - we show the ending message and exit the loop
        if scene.is_ending {
            let message = get_ending_message(&player, &current_scene_id);
            println!("\n*** {} ***", message);
            break;
        }

        // Get player's choice (1-based input), convert to 0-based index, get that choice
        let choice_index = get_player_choice(scene);
        let choice = &scene.choices[choice_index.expect("Invalid choice index")];
        apply_choice(&mut player, choice);  // Mutate player with choice effects
        current_scene_id = choice.next_scene.clone();  // Move to next scene

        // Check if they died from the damage
        if !player.is_alive() {
            println!("\n*** You have fallen. Game Over. ***");
            break;
        }
    }
}

/// Prompts the player to play again. Returns true if they want to continue.
/// We loop until they give a valid y/n answer - no invalid input escapes!
fn play_again() -> bool {
    loop {
        print!("\nPlay again? (y/n): ");
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let trimmed = input.trim().to_lowercase();  // "Y" and "y" both work
        if trimmed == "y" || trimmed == "yes" {
            return true;
        }
        if trimmed == "n" || trimmed == "no" {
            return false;
        }
        println!("Please enter 'y' or 'n'.");
    }
}

// =============================================================================
//  WRAP-UP - Entry point
//  Recap: variables, expressions, conditionals, loops, functions, Vec, HashMap, struct, impl
// =============================================================================

/// Entry point: prints the title, builds the story, and runs the game loop with play-again support.
/// The outer loop: play a game -> ask play again? -> if no, break and exit.
fn main() {
    println!("=== Rust Choice Adventure ===\n");
    println!("A short fantasy story. Your choices affect health, treasure, and the ending.\n");

    let story = build_story();  // Build once - we reuse it for every play-through

    loop {
        game_loop(&story);  // &story = borrow, so game_loop can read it without taking ownership
        if !play_again() {
            println!("\nThanks for playing!");
            break;
        }
    }
}
