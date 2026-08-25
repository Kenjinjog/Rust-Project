use rand::Rng;
use serde::{Deserialize, Serialize};
use std::{fs, io};
use uuid::Uuid;

const SAVE_FILE: &str = "savegame.txt";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Rarity {
    Common,     // ~ 1/2 to 1/20
    Uncommon,   // ~ 1/50 to 1/150
    Rare,       // ~ 1/250 to 1/950
    Epic,       // ~ 1/1k to 1/10k
    Legendary,  // ~ 1/15k to 1/100k
    Mythic,     // ~ 1/250k to 1/1M
    Secret,     // The impossible ones
    Challenged, // The true challenges
}

impl Serialize for Rarity {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("Rarity", 2)?;
        state.serialize_field("label", &self.label())?;
        state.serialize_field("color", &self.color())?;
        state.end()
    }
}

impl Rarity {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Common => "Common",
            Self::Uncommon => "Uncommon",
            Self::Rare => "Rare",
            Self::Epic => "Epic",
            Self::Legendary => "Legendary",
            Self::Mythic => "Mythic",
            Self::Secret => "SECRET",
            Self::Challenged => "Challenged",
        }
    }

    pub fn color(&self) -> &'static str {
        match self {
            Self::Common => "#95A5A6",     // Grey
            Self::Uncommon => "#2ECC71",   // Green
            Self::Rare => "#3498DB",       // Blue
            Self::Epic => "#9B59B6",       // Purple
            Self::Legendary => "#F1C40F",  // Gold
            Self::Mythic => "#E74C3C",     // Red
            Self::Secret => "#E67E22",     // Orange
            Self::Challenged => "#ff00ff", // Magenta
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reward {
    pub name: &'static str,
    pub value: i32,
    pub rarity: Rarity,
    pub icon: &'static str,
    pub image_url: Option<&'static str>,
    pub font_family: Option<&'static str>,
    pub luck_bonus: u32,
    pub chance_denominator: u32,
}

const REWARDS: &[Reward] = &[
    // Secret
    Reward {
        name: "TRIPLE T",
        value: 1_000_000,
        rarity: Rarity::Challenged,
        icon: "fa-trophy",
        image_url: Some("/images/rewards/TRIPLE%20T.jpg"),
        font_family: Some("'Orbitron', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 1_000_000,
    },
    Reward {
        name: "Dahbaby Lets Go",
        value: 1_000_000,
        rarity: Rarity::Secret,
        icon: "fa-skull-crossbones",
        image_url: Some("/images/rewards/DAHBABY%20LETS%20GO.jpg"),
        font_family: Some("'Creepster', cursive"),
        luck_bonus: 0,
        chance_denominator: 1_000_000,
    },
    // Mythic
    Reward {
        name: "Bold and Brash",
        value: 500_000,
        rarity: Rarity::Mythic,
        icon: "fa-palette",
        image_url: Some("/images/rewards/BOLD%20AND%20BRASH.jpg"),
        font_family: Some("'Special Elite', cursive"),
        luck_bonus: 0,
        chance_denominator: 500_000,
    },
    Reward {
        name: "COCODRILLO EXPLODATO",
        value: 500_000,
        rarity: Rarity::Mythic,
        icon: "fa-diamond",
        image_url: Some("/images/rewards/COCODRILLO%20EXPLODATO.jpg"),
        font_family: Some("'Uncial Antiqua', cursive"),
        luck_bonus: 0,
        chance_denominator: 500_000,
    },
    Reward {
        name: "Sour Candy Ads",
        value: 250_000,
        rarity: Rarity::Mythic,
        icon: "fa-crown",
        image_url: Some("/images/rewards/SOUR%20CANDY%20ADS.jpg"),
        font_family: Some("'Cinzel', serif"),
        luck_bonus: 0,
        chance_denominator: 250_000,
    },
    // Legendary
    Reward {
        name: "YARA YARA",
        value: 110_000,
        rarity: Rarity::Legendary,
        icon: "fa-star-of-life",
        image_url: Some("/images/rewards/YARA%20YARA.jpg"),
        font_family: Some("'Jost', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 110_000,
    },
    Reward {
        name: "BACKROOMS",
        value: 100_000,
        rarity: Rarity::Legendary,
        icon: "fa-dice",
        image_url: Some("/images/rewards/BACKROOMS.jpg"),
        font_family: Some("'Rubik', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 100_000,
    },
    Reward {
        name: "Chad Freddy",
        value: 50_000,
        rarity: Rarity::Legendary,
        icon: "fa-shield-halved",
        image_url: Some("/images/rewards/CHAD%20FREDDY.jpg"),
        font_family: Some("'Orbitron', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 50_000,
    },
    Reward {
        name: "Snapback to reality",
        value: 25_000,
        rarity: Rarity::Legendary,
        icon: "fa-burst",
        image_url: Some("/images/rewards/SNAPBACK%20TO%20REALITY.jpg"),
        font_family: Some("'Bebas Neue', cursive"),
        luck_bonus: 0,
        chance_denominator: 25_000,
    },
    Reward {
        name: "TIKI TIKI TIKI",
        value: 20_000,
        rarity: Rarity::Legendary,
        icon: "fa-drum",
        image_url: Some("/images/rewards/TIKI%20TIKI%20TIKI.jpg"),
        font_family: Some("'Creepster', cursive"),
        luck_bonus: 0,
        chance_denominator: 20_000,
    },
    Reward {
        name: "Symphony",
        value: 20_000,
        rarity: Rarity::Legendary,
        icon: "fa-book-skull",
        image_url: Some("/images/rewards/SYMPHONY.jpg"),
        font_family: Some("'Special Elite', cursive"),
        luck_bonus: 0,
        chance_denominator: 20_000,
    },
    Reward {
        name: "Drooling Patrick",
        value: 15_000,
        rarity: Rarity::Legendary,
        icon: "fa-brain",
        image_url: Some("/images/rewards/DROOLING%20PATRICK.jpg"),
        font_family: Some("'Jost', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 15_000,
    },
    // Epic
    Reward {
        name: "The",
        value: 10_000,
        rarity: Rarity::Epic,
        icon: "fa-lightbulb",
        image_url: Some("/images/rewards/THE.jpg"),
        font_family: Some("'Jost', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 10_000,
    },
    Reward {
        name: "CHAD",
        value: 7_500,
        rarity: Rarity::Epic,
        icon: "fa-comment-dots",
        image_url: Some("/images/rewards/CHAD.jpg"),
        font_family: Some("'Rubik', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 7_500,
    },
    Reward {
        name: "Thousand Yard Stare",
        value: 5_000,
        rarity: Rarity::Epic,
        icon: "fa-dove",
        image_url: Some("/images/rewards/THOUSAND%20YARD%20STARE.jpg"),
        font_family: Some("'Cinzel', serif"),
        luck_bonus: 0,
        chance_denominator: 5_000,
    },
    Reward {
        name: "Fih",
        value: 4_000,
        rarity: Rarity::Epic,
        icon: "fa-star",
        image_url: Some("/images/rewards/FIH.jpg"),
        font_family: Some("'Bebas Neue', cursive"),
        luck_bonus: 0,
        chance_denominator: 4_000,
    },
    Reward {
        name: "Shocked Skull",
        value: 3_000,
        rarity: Rarity::Epic,
        icon: "fa-shield",
        image_url: Some("/images/rewards/SHOCKED%20SKULL.jpg"),
        font_family: Some("'Orbitron', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 3_000,
    },
    Reward {
        name: "BRO FOUND THE SECRET ENDING",
        value: 2_500,
        rarity: Rarity::Epic,
        icon: "fa-door-open",
        image_url: Some("/images/rewards/BRO%20FOUND%20THE%20SECRET%20ENDING.jpg"),
        font_family: Some("'Special Elite', cursive"),
        luck_bonus: 0,
        chance_denominator: 2_500,
    },
    Reward {
        name: "A Juicy Watermelon",
        value: 1000,
        rarity: Rarity::Epic,
        icon: "fa-seedling",
        image_url: Some("/images/rewards/A%20JUICY%20WATERMELON.jpg"),
        font_family: Some("'Rubik', sans-serif"),
        luck_bonus: 100,
        chance_denominator: 2_000,
    },
    Reward {
        name: "TOM PEARL",
        value: 10_000,
        rarity: Rarity::Epic,
        icon: "fa-gem",
        image_url: Some("/images/rewards/TOM%20PEARL.jpg"),
        font_family: Some("'Cinzel', serif"),
        luck_bonus: 0,
        chance_denominator: 10_000,
    },
    Reward {
        name: "What is he thinking",
        value: 2_000,
        rarity: Rarity::Epic,
        icon: "fa-user-doctor",
        image_url: Some("/images/rewards/WHAT%20IS%20HE%20THINKING.jpg"),
        font_family: Some("'Creepster', cursive"),
        luck_bonus: 0,
        chance_denominator: 2_000,
    },
    Reward {
        name: "The Alpha",
        value: 1_111,
        rarity: Rarity::Epic,
        icon: "fa-person-running",
        image_url: Some("/images/rewards/THE%20ALPHA.jpg"),
        font_family: Some("'Bebas Neue', cursive"),
        luck_bonus: 0,
        chance_denominator: 1_111,
    },
    Reward {
        name: "When she said no",
        value: 1_000,
        rarity: Rarity::Epic,
        icon: "fa-award",
        image_url: Some("/images/rewards/WHEN%20SHE%20SAID%20NO.jpg"),
        font_family: Some("'Cinzel', serif"),
        luck_bonus: 0,
        chance_denominator: 1_000,
    },
    // Rare
    Reward {
        name: "ABSOLUTE CINEMA²",
        value: 950,
        rarity: Rarity::Rare,
        icon: "fa-film",
        image_url: Some("/images/rewards/ABSOLUTE%20CINEMA.jpg"),
        font_family: Some("'Cinzel', serif"),
        luck_bonus: 0,
        chance_denominator: 950,
    },
    Reward {
        name: "Bro Ascended",
        value: 900,
        rarity: Rarity::Rare,
        icon: "fa-arrow-up-from-ground-water",
        image_url: Some("/images/rewards/BRO%20ASCENDED.jpg"),
        font_family: Some("'Orbitron', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 900,
    },
    Reward {
        name: "What the dog doin",
        value: 850,
        rarity: Rarity::Rare,
        icon: "fa-dumbbell",
        image_url: Some("/images/rewards/WHAT%20THE%20DOG%20DOING.jpg"),
        font_family: Some("'Bebas Neue', cursive"),
        luck_bonus: 0,
        chance_denominator: 850,
    },
    Reward {
        name: "Jackpot",
        value: 800,
        rarity: Rarity::Rare,
        icon: "fa-gamepad",
        image_url: Some("/images/rewards/JACKPOT.jpg"),
        font_family: Some("'Press Start 2P', cursive"),
        luck_bonus: 0,
        chance_denominator: 800,
    },
    Reward {
        name: "Kwebbelkop",
        value: 750,
        rarity: Rarity::Rare,
        icon: "fa-arrows-rotate",
        image_url: Some("/images/rewards/KWEBBELKOP.jpg"),
        font_family: Some("'Jost', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 750,
    },
    Reward {
        name: "Juan",
        value: 700,
        rarity: Rarity::Rare,
        icon: "fa-book-open",
        image_url: Some("/images/rewards/JUAN.jpg"),
        font_family: Some("'Cinzel', serif"),
        luck_bonus: 0,
        chance_denominator: 700,
    },
    Reward {
        name: "I need more bullets",
        value: 666,
        rarity: Rarity::Rare,
        icon: "fa-heart",
        image_url: Some("/images/rewards/I%20NEED%20MORE%20BULLETS.jpg"),
        font_family: Some("'Lobster', cursive"),
        luck_bonus: 0,
        chance_denominator: 666,
    },
    Reward {
        name: "Von Stare",
        value: 600,
        rarity: Rarity::Rare,
        icon: "fa-hand-fist",
        image_url: Some("/images/rewards/VON%20STARE.jpg"),
        font_family: Some("'Bebas Neue', cursive"),
        luck_bonus: 0,
        chance_denominator: 600,
    },
    Reward {
        name: "Domain Expansion",
        value: 500,
        rarity: Rarity::Rare,
        icon: "fa-circle-nodes",
        image_url: Some("/images/rewards/DOMAIN%20EXPANSION.jpg"),
        font_family: Some("'Uncial Antiqua', cursive"),
        luck_bonus: 0,
        chance_denominator: 500,
    },
    Reward {
        name: "A Can of Coke",
        value: 100,
        rarity: Rarity::Rare,
        icon: "fa-mug-saucer",
        image_url: Some("/images/rewards/A%20CAN%20OF%20COKE.jpg"),
        font_family: Some("'Lobster', cursive"),
        luck_bonus: 20,
        chance_denominator: 400,
    },
    Reward {
        name: "Besok Sabtu",
        value: 300,
        rarity: Rarity::Rare,
        icon: "fa-fire",
        image_url: Some("/images/rewards/BESOK%20SABTU.jpg"),
        font_family: Some("'Rubik', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 300,
    },
    Reward {
        name: "Let Him Cook",
        value: 250,
        rarity: Rarity::Rare,
        icon: "fa-kitchen-set",
        image_url: Some("/images/rewards/LET%20HIM%20COOK.jpg"),
        font_family: Some("'Lobster', cursive"),
        luck_bonus: 0,
        chance_denominator: 250,
    },
    // Uncommon
    Reward {
        name: "Lock In",
        value: 150,
        rarity: Rarity::Uncommon,
        icon: "fa-lock",
        image_url: Some("/images/rewards/LOCK%20IN.jpg"),
        font_family: Some("'Orbitron', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 150,
    },
    Reward {
        name: "Totya",
        value: 125,
        rarity: Rarity::Uncommon,
        icon: "fa-person",
        image_url: Some("/images/rewards/TOTYA.jpg"),
        font_family: Some("'Bebas Neue', cursive"),
        luck_bonus: 0,
        chance_denominator: 125,
    },
    Reward {
        name: "Absolute Cinema",
        value: 100,
        rarity: Rarity::Uncommon,
        icon: "fa-ticket",
        image_url: Some("/images/rewards/ABSOLUTE%20CINEMA.jpg"),
        font_family: Some("'Cinzel', serif"),
        luck_bonus: 0,
        chance_denominator: 100,
    },
    Reward {
        name: "Doro",
        value: 75,
        rarity: Rarity::Uncommon,
        icon: "fa-trophy",
        image_url: Some("/images/rewards/DORO.jpg"),
        font_family: Some("'Lobster', cursive"),
        luck_bonus: 0,
        chance_denominator: 75,
    },
    Reward {
        name: "A Refreshing Water",
        value: 25,
        rarity: Rarity::Uncommon,
        icon: "fa-glass-water",
        image_url: Some("/images/rewards/REFRESHING%20WATER.jpg"),
        font_family: Some("'Jost', sans-serif"),
        luck_bonus: 10,
        chance_denominator: 70,
    },
    Reward {
        name: "Sus",
        value: 60,
        rarity: Rarity::Uncommon,
        icon: "fa-user-secret",
        image_url: Some("/images/rewards/SUS.jpg"),
        font_family: Some("'Creepster', cursive"),
        luck_bonus: 0,
        chance_denominator: 60,
    },
    Reward {
        name: "Nah I'd Win",
        value: 50,
        rarity: Rarity::Uncommon,
        icon: "fa-khanda",
        image_url: Some("/images/rewards/NAH%20I%27D%20WIN.jpg"),
        font_family: Some("'Jost', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 50,
    },
    // Common
    Reward {
        name: "Garamararam",
        value: 20,
        rarity: Rarity::Common,
        icon: "fa-fire-burner",
        image_url: Some("/images/rewards/GARAMARARAM.jpg"),
        font_family: Some("'Rubik', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 10,
    },
    Reward {
        name: "Skill Issue",
        value: 15,
        rarity: Rarity::Common,
        icon: "fa-gamepad",
        image_url: Some("/images/rewards/SKILL%20ISSUE.jpg"),
        font_family: Some("'Press Start 2P', cursive"),
        luck_bonus: 0,
        chance_denominator: 10,
    },
    Reward {
        name: "Ah yes, the Negotiator",
        value: 10,
        rarity: Rarity::Common,
        icon: "fa-face-thinking",
        image_url: Some("/images/rewards/AH%20YES%20THE%20NEGIOTIATOR.jpg"),
        font_family: Some("'Jost', sans-serif"),
        luck_bonus: 0,
        chance_denominator: 10,
    },
    Reward {
        name: "Nobody Cares",
        value: 5,
        rarity: Rarity::Common,
        icon: "fa-ear-listen",
        image_url: Some("/images/rewards/NOBODY%20CARES.jpg"),
        font_family: Some("'Bebas Neue', cursive"),
        luck_bonus: 0,
        chance_denominator: 10,
    },
];

pub fn get_all_rewards() -> Vec<Reward> {
    REWARDS.to_vec()
}

#[derive(Debug, Clone, Serialize)]
pub struct ShopItem {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub price: i32,
    pub luck_bonus: u32,
    pub roll_speed_bonus: u32,
    pub icon: &'static str,
}

const SHOP_ITEMS: &[ShopItem] = &[
    // Existing Items
    ShopItem {
        id: "water",
        name: "Refreshing Water",
        description: "+10 Luck",
        price: 10,
        luck_bonus: 10,
        roll_speed_bonus: 0,
        icon: "fa-glass-water",
    },
    ShopItem {
        id: "coke",
        name: "Can of Coke",
        description: "+20 Luck",
        price: 20,
        luck_bonus: 20,
        roll_speed_bonus: 0,
        icon: "fa-mug-saucer",
    },
    ShopItem {
        id: "watermelon",
        name: "Juicy Watermelon",
        description: "+100 Luck",
        price: 100,
        luck_bonus: 100,
        roll_speed_bonus: 0,
        icon: "fa-seedling",
    },
    // New Items
    ShopItem {
        id: "speed_potion",
        name: "Speed Potion",
        description: "+10% Roll Speed",
        price: 10,
        luck_bonus: 0,
        roll_speed_bonus: 10,
        icon: "fa-flask-vial",
    },
    ShopItem {
        id: "sasas",
        name: "Sasas",
        description: "+100% Roll Speed",
        price: 50,
        luck_bonus: 0,
        roll_speed_bonus: 100,
        icon: "fa-bolt",
    },
    ShopItem {
        id: "lao_gan_ma",
        name: "Lao Gan Ma",
        description: "+100% Speed, +1000 Luck",
        price: 1000,
        luck_bonus: 1000,
        roll_speed_bonus: 100,
        icon: "fa-pepper-hot",
    },
];

pub fn get_shop_items() -> Vec<ShopItem> {
    SHOP_ITEMS.to_vec()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoundReward {
    pub id: String,
    pub locked: bool,
    pub name: String,
    pub value: i32,
    pub rarity: Rarity,
    pub icon: String,
    pub is_custom: bool,
    pub image_url: Option<String>,
    pub font_family: Option<String>,
    pub chance_denominator: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomRewardTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub image_url: String,
    pub rarity: Rarity,
    pub min_value: i32,
    pub max_value: i32,
    pub active: bool,
}

impl CustomRewardTemplate {
    pub fn new(
        id: String,
        name: String,
        description: String,
        image_url: String,
        rarity: Rarity,
        min_value: i32,
        max_value: i32,
    ) -> Self {
        Self {
            id,
            name,
            description,
            image_url,
            rarity,
            min_value,
            max_value,
            active: true,
        }
    }

    pub fn generate_value(&self) -> i32 {
        if self.min_value == self.max_value {
            self.min_value
        } else {
            rand::thread_rng().gen_range(self.min_value..=self.max_value)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub coins: i32,
    pub luck: u32,
    pub custom_rewards: Vec<CustomRewardTemplate>,
    pub inventory: Vec<FoundReward>,
    pub roll_count: u32,
    pub roll_speed_buff: u32,
    #[serde(default)]
    pub pity_rare: u32,
    #[serde(default)]
    pub pity_epic: u32,
}

impl Player {
    pub fn new() -> Self {
        Self {
            coins: 500,
            luck: 5,
            custom_rewards: vec![],
            inventory: vec![],
            roll_count: 0,
            roll_speed_buff: 0,
            pity_rare: 0,
            pity_epic: 0,
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let data = serde_json::to_string_pretty(self)?;
        fs::write(SAVE_FILE, data)
    }

    pub fn load() -> Self {
        fs::read_to_string(SAVE_FILE)
            .ok()
            .and_then(|contents| serde_json::from_str(&contents).ok())
            .unwrap_or_else(Self::new)
    }

    pub fn add_custom_reward(&mut self, template: CustomRewardTemplate) -> bool {
        if !self.custom_rewards.iter().any(|r| r.id == template.id) {
            self.custom_rewards.push(template);
            true
        } else {
            false
        }
    }

    pub fn remove_custom_reward(&mut self, id: &str) -> bool {
        if let Some(pos) = self.custom_rewards.iter().position(|r| r.id == id) {
            self.custom_rewards.remove(pos);
            true
        } else {
            false
        }
    }
}

pub const ROLL_COST: i32 = 10;

fn perform_roll(luck: u32) -> Reward {
    let current_luck = luck;
    const MAX_ROLL: u32 = 1_000_000;
    let base_roll = rand::thread_rng().gen_range(1..=MAX_ROLL);

    let luck_modifier = (current_luck as f64 / 100.0).min(0.95);
    let adjusted_roll = base_roll as f64 * (1.0 - luck_modifier);
    let roll = adjusted_roll.round().max(1.0) as u32;

    for reward in REWARDS.iter() {
        let chance = (MAX_ROLL / reward.chance_denominator).max(1);
        if roll <= chance {
            return reward.clone();
        }
    }

    REWARDS.last().unwrap().clone() // Default to the most common
}

fn pity_reward(player: &Player) -> Option<Reward> {
    if player.pity_epic >= 99 {
        return REWARDS
            .iter()
            .find(|reward| reward.rarity == Rarity::Epic)
            .cloned();
    }
    if player.pity_rare >= 24 {
        return REWARDS
            .iter()
            .find(|reward| reward.rarity == Rarity::Rare)
            .cloned();
    }
    None
}

fn try_get_custom_reward(
    player: &mut Player,
    base_rarity: Rarity,
) -> Option<(Reward, (CustomRewardTemplate, i32))> {
    let active_customs: Vec<_> = player
        .custom_rewards
        .iter()
        .filter(|r| r.active && r.rarity == base_rarity)
        .collect();

    if !active_customs.is_empty() && rand::thread_rng().gen_range(0..100) < 30 {
        let idx = rand::thread_rng().gen_range(0..active_customs.len());
        let custom = active_customs[idx].clone();
        let value = custom.generate_value();

        let display_reward = Reward {
            name: "Custom Reward Found!",
            value,
            rarity: custom.rarity,
            icon: "fa-star",
            image_url: None,
            font_family: None,
            luck_bonus: 0,
            chance_denominator: 0,
        };
        return Some((display_reward, (custom, value)));
    }

    None
}

pub enum RollOutcome {
    Standard(Reward),
    Custom(Reward, CustomRewardTemplate, i32),
}

pub fn apply_roll_outcome(player: &mut Player, outcome: RollOutcome) {
    match outcome {
        RollOutcome::Standard(reward) => {
            player.coins += reward.value;
            player.luck += reward.luck_bonus;
            add_reward_to_inventory(player, &reward);
        }
        RollOutcome::Custom(display_reward, custom_template, value) => {
            add_custom_reward_to_inventory(player, &custom_template, value);
            player.coins += display_reward.value;
        }
    }
}

pub fn play_round_with_custom(
    player: &mut Player,
) -> Option<(Reward, Option<(CustomRewardTemplate, i32)>)> {
    if player.coins < ROLL_COST {
        return None;
    }
    player.coins -= ROLL_COST;
    player.roll_count += 1;

    let base_reward = pity_reward(player).unwrap_or_else(|| perform_roll(player.luck));

    // Try to substitute with a custom reward of the same rarity
    if let Some(custom_result) = try_get_custom_reward(player, base_reward.rarity) {
        update_pity(player, base_reward.rarity);
        return Some((custom_result.0, Some(custom_result.1)));
    }

    update_pity(player, base_reward.rarity);

    Some((base_reward, None))
}

fn update_pity(player: &mut Player, rarity: Rarity) {
    if matches!(
        rarity,
        Rarity::Rare
            | Rarity::Epic
            | Rarity::Legendary
            | Rarity::Mythic
            | Rarity::Secret
            | Rarity::Challenged
    ) {
        player.pity_rare = 0;
    } else {
        player.pity_rare = player.pity_rare.saturating_add(1);
    }

    if matches!(
        rarity,
        Rarity::Epic | Rarity::Legendary | Rarity::Mythic | Rarity::Secret | Rarity::Challenged
    ) {
        player.pity_epic = 0;
    } else {
        player.pity_epic = player.pity_epic.saturating_add(1);
    }
}

fn add_reward_to_inventory(player: &mut Player, reward: &Reward) {
    player.inventory.push(FoundReward {
        id: Uuid::new_v4().to_string(),
        locked: false,
        name: reward.name.to_string(),
        value: reward.value,
        rarity: reward.rarity,
        icon: reward.icon.to_string(),
        is_custom: false,
        image_url: reward.image_url.map(|s| s.to_string()),
        font_family: reward.font_family.map(|s| s.to_string()),
        chance_denominator: reward.chance_denominator,
    });
}

fn add_custom_reward_to_inventory(
    player: &mut Player,
    template: &CustomRewardTemplate,
    value: i32,
) {
    player.inventory.push(FoundReward {
        id: Uuid::new_v4().to_string(),
        locked: false,
        name: template.name.clone(),
        value,
        rarity: template.rarity,
        icon: "fa-star".to_string(),
        is_custom: true,
        image_url: Some(template.image_url.clone()),
        font_family: None,
        chance_denominator: 0,
    });
}

pub const BLANK_CARD_COST: i32 = 100;

pub fn buy_item(player: &mut Player, item_id: &str) -> Result<(), &'static str> {
    if let Some(item) = SHOP_ITEMS.iter().find(|&i| i.id == item_id) {
        if player.coins >= item.price {
            player.coins -= item.price;
            player.luck += item.luck_bonus;
            player.roll_speed_buff += item.roll_speed_bonus;
            // We don't add consumables to the inventory, they are used instantly.
            Ok(())
        } else {
            Err("Not enough coins.")
        }
    } else {
        Err("Item not found.")
    }
}

pub fn toggle_lock_reward(player: &mut Player, reward_id: &str) -> bool {
    if let Some(reward) = player.inventory.iter_mut().find(|r| r.id == reward_id) {
        reward.locked = !reward.locked;
        true
    } else {
        false
    }
}

pub fn delete_rewards(player: &mut Player, reward_ids: &[String]) {
    // Retain only the rewards whose IDs are NOT in the deletion list, or are locked.
    player
        .inventory
        .retain(|reward| !reward_ids.contains(&reward.id) || reward.locked);
}
