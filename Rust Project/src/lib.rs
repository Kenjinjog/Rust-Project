use rand::Rng;
use std::{fs, io};
use serde::{Deserialize, Serialize};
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
            Self::Common => "#95A5A6",      // Grey
            Self::Uncommon => "#2ECC71",    // Green
            Self::Rare => "#3498DB",        // Blue
            Self::Epic => "#9B59B6",        // Purple
            Self::Legendary => "#F1C40F",   // Gold
            Self::Mythic => "#E74C3C",      // Red
            Self::Secret => "#E67E22",      // Orange
            Self::Challenged => "#ff00ff",  // Magenta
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
    Reward { name: "TRIPLE T", value: 1_000_000, rarity: Rarity::Challenged, icon: "fa-trophy", image_url: Some("/images/rewards/triple-t.jpg"), font_family: Some("'Orbitron', sans-serif"), luck_bonus: 0, chance_denominator: 1_000_000 },
    Reward { name: "YOU SHOULD NOT HAVE ROLLED THIS 💀", value: 1_000_000, rarity: Rarity::Secret, icon: "fa-skull-crossbones", image_url: Some("/images/rewards/you-should-not-have-rolled-this.jpg"), font_family: Some("'Creepster', cursive"), luck_bonus: 0, chance_denominator: 1_000_000 },
    // Mythic
    Reward { name: "Bold and Brash", value: 500_000, rarity: Rarity::Mythic, icon: "fa-palette", image_url: Some("/images/rewards/bold-and-brash.jpg"), font_family: Some("'Special Elite', cursive"), luck_bonus: 0, chance_denominator: 500_000 },
    Reward { name: "IMPOSSIBLE", value: 500_000, rarity: Rarity::Mythic, icon: "fa-diamond", image_url: Some("/images/rewards/impossible.jpg"), font_family: Some("'Uncial Antiqua', cursive"), luck_bonus: 0, chance_denominator: 500_000 },
    Reward { name: "THE CHOSEN ONE", value: 250_000, rarity: Rarity::Mythic, icon: "fa-crown", image_url: Some("/images/rewards/the-chosen-one.jpg"), font_family: Some("'Cinzel', serif"), luck_bonus: 0, chance_denominator: 250_000 },
    // Legendary
    Reward { name: "YARA YARA", value: 110_000, rarity: Rarity::Legendary, icon: "fa-star-of-life", image_url: Some("/images/rewards/yara-yara.jpg"), font_family: Some("'Jost', sans-serif"), luck_bonus: 0, chance_denominator: 110_000 },
    Reward { name: "RNG GOD", value: 100_000, rarity: Rarity::Legendary, icon: "fa-dice", image_url: Some("/images/rewards/rng-god.jpg"), font_family: Some("'Rubik', sans-serif"), luck_bonus: 0, chance_denominator: 100_000 },
    Reward { name: "THE UNTOUCHABLE", value: 50_000, rarity: Rarity::Legendary, icon: "fa-shield-halved", image_url: Some("/images/rewards/the-untouchable.jpg"), font_family: Some("'Orbitron', sans-serif"), luck_bonus: 0, chance_denominator: 50_000 },
    Reward { name: "REALITY BREAKER", value: 25_000, rarity: Rarity::Legendary, icon: "fa-burst", image_url: Some("/images/rewards/reality-breaker.jpg"), font_family: Some("'Bebas Neue', cursive"), luck_bonus: 0, chance_denominator: 25_000 },
    Reward { name: "TIKI TIKI TIKI", value: 20_000, rarity: Rarity::Legendary, icon: "fa-drum", image_url: Some("/images/rewards/tiki-tiki-tiki.jpg"), font_family: Some("'Creepster', cursive"), luck_bonus: 0, chance_denominator: 20_000 },
    Reward { name: "FORBIDDEN KNOWLEDGE", value: 20_000, rarity: Rarity::Legendary, icon: "fa-book-skull", image_url: Some("/images/rewards/forbidden-knowledge.jpg"), font_family: Some("'Special Elite', cursive"), luck_bonus: 0, chance_denominator: 20_000 },
    Reward { name: "THE ONE WHO KNOWS", value: 15_000, rarity: Rarity::Legendary, icon: "fa-brain", image_url: Some("/images/rewards/the-one-who-knows.jpg"), font_family: Some("'Jost', sans-serif"), luck_bonus: 0, chance_denominator: 15_000 },
    // Epic
    Reward { name: "BRO USED 100% OF HIS BRAIN", value: 10_000, rarity: Rarity::Epic, icon: "fa-lightbulb", image_url: Some("/images/rewards/bro-used-100-of-his-brain.jpg"), font_family: Some("'Jost', sans-serif"), luck_bonus: 0, chance_denominator: 10_000 },
    Reward { name: "THE RNG HAS SPOKEN", value: 7_500, rarity: Rarity::Epic, icon: "fa-comment-dots", image_url: Some("/images/rewards/the-rng-has-spoken.jpg"), font_family: Some("'Rubik', sans-serif"), luck_bonus: 0, chance_denominator: 7_500 },
    Reward { name: "HEAVEN'S CHOSEN", value: 5_000, rarity: Rarity::Epic, icon: "fa-dove", image_url: Some("/images/rewards/heavens-chosen.jpg"), font_family: Some("'Cinzel', serif"), luck_bonus: 0, chance_denominator: 5_000 },
    Reward { name: "MAIN CHARACTER", value: 4_000, rarity: Rarity::Epic, icon: "fa-star", image_url: Some("/images/rewards/main-character.jpg"), font_family: Some("'Bebas Neue', cursive"), luck_bonus: 0, chance_denominator: 4_000 },
    Reward { name: "PLOT ARMOR", value: 3_000, rarity: Rarity::Epic, icon: "fa-shield", image_url: Some("/images/rewards/plot-armor.jpg"), font_family: Some("'Orbitron', sans-serif"), luck_bonus: 0, chance_denominator: 3_000 },
    Reward { name: "BRO FOUND THE SECRET ENDING", value: 2_500, rarity: Rarity::Epic, icon: "fa-door-open", image_url: Some("/images/rewards/bro-found-the-secret-ending.jpg"), font_family: Some("'Special Elite', cursive"), luck_bonus: 0, chance_denominator: 2_500 },
    Reward { name: "A Juicy Watermelon", value: 1000, rarity: Rarity::Epic, icon: "fa-seedling", image_url: Some("/images/rewards/watermelon.jpg"), font_family: Some("'Rubik', sans-serif"), luck_bonus: 100, chance_denominator: 2_000 },
    Reward { name: "TOM PEARL", value: 10_000, rarity: Rarity::Epic, icon: "fa-gem", image_url: Some("/images/rewards/tom-pearl.jpg"), font_family: Some("'Cinzel', serif"), luck_bonus: 0, chance_denominator: 10_000 },
    Reward { name: "THEY CALLED HIM CRAZY", value: 2_000, rarity: Rarity::Epic, icon: "fa-user-doctor", image_url: Some("/images/rewards/they-called-him-crazy.jpg"), font_family: Some("'Creepster', cursive"), luck_bonus: 0, chance_denominator: 2_000 },
    Reward { name: "GOD'S FAVORITE GAMBLER", value: 1_500, rarity: Rarity::Epic, icon: "fa-clover", image_url: Some("/images/rewards/gods-favorite-gambler.jpg"), font_family: Some("'Lobster', cursive"), luck_bonus: 0, chance_denominator: 1_500 },
    Reward { name: "HE CAN'T KEEP GETTING AWAY WITH THIS", value: 1_111, rarity: Rarity::Epic, icon: "fa-person-running", image_url: Some("/images/rewards/he-cant-keep-getting-away-with-this.jpg"), font_family: Some("'Bebas Neue', cursive"), luck_bonus: 0, chance_denominator: 1_111 },
    Reward { name: "THE HONORED ONE", value: 1_000, rarity: Rarity::Epic, icon: "fa-award", image_url: Some("/images/rewards/the-honored-one.jpg"), font_family: Some("'Cinzel', serif"), luck_bonus: 0, chance_denominator: 1_000 },
    // Rare
    Reward { name: "ABSOLUTE CINEMA²", value: 950, rarity: Rarity::Rare, icon: "fa-film", image_url: Some("/images/rewards/absolute-cinema-squared.jpg"), font_family: Some("'Cinzel', serif"), luck_bonus: 0, chance_denominator: 950 },
    Reward { name: "Bro Ascended", value: 900, rarity: Rarity::Rare, icon: "fa-arrow-up-from-ground-water", image_url: Some("/images/rewards/bro-ascended.jpg"), font_family: Some("'Orbitron', sans-serif"), luck_bonus: 0, chance_denominator: 900 },
    Reward { name: "Built Different", value: 850, rarity: Rarity::Rare, icon: "fa-dumbbell", image_url: Some("/images/rewards/built-different.jpg"), font_family: Some("'Bebas Neue', cursive"), luck_bonus: 0, chance_denominator: 850 },
    Reward { name: "CEO of Gaming", value: 800, rarity: Rarity::Rare, icon: "fa-gamepad", image_url: Some("/images/rewards/ceo-of-gaming.jpg"), font_family: Some("'Press Start 2P', cursive"), luck_bonus: 0, chance_denominator: 800 },
    Reward { name: "Nah, I'd Adapt", value: 750, rarity: Rarity::Rare, icon: "fa-arrows-rotate", image_url: Some("/images/rewards/nah-id-adapt.jpg"), font_family: Some("'Jost', sans-serif"), luck_bonus: 0, chance_denominator: 750 },
    Reward { name: "Peak Fiction", value: 700, rarity: Rarity::Rare, icon: "fa-book-open", image_url: Some("/images/rewards/peak-fiction.jpg"), font_family: Some("'Cinzel', serif"), luck_bonus: 0, chance_denominator: 700 },
    Reward { name: "You Are My Special", value: 666, rarity: Rarity::Rare, icon: "fa-heart", image_url: Some("/images/rewards/you-are-my-special.jpg"), font_family: Some("'Lobster', cursive"), luck_bonus: 0, chance_denominator: 666 },
    Reward { name: "Stand Proud", value: 600, rarity: Rarity::Rare, icon: "fa-hand-fist", image_url: Some("/images/rewards/stand-proud.jpg"), font_family: Some("'Bebas Neue', cursive"), luck_bonus: 0, chance_denominator: 600 },
    Reward { name: "Domain Expansion", value: 500, rarity: Rarity::Rare, icon: "fa-circle-nodes", image_url: Some("/images/rewards/domain-expansion.jpg"), font_family: Some("'Uncial Antiqua', cursive"), luck_bonus: 0, chance_denominator: 500 },
    Reward { name: "A Can of Coke", value: 100, rarity: Rarity::Rare, icon: "fa-mug-saucer", image_url: Some("/images/rewards/coke.jpg"), font_family: Some("'Lobster', cursive"), luck_bonus: 20, chance_denominator: 400 },
    Reward { name: "Bro Has Aura", value: 300, rarity: Rarity::Rare, icon: "fa-fire", image_url: Some("/images/rewards/bro-has-aura.jpg"), font_family: Some("'Rubik', sans-serif"), luck_bonus: 0, chance_denominator: 300 },
    Reward { name: "Let Him Cook", value: 250, rarity: Rarity::Rare, icon: "fa-kitchen-set", image_url: Some("/images/rewards/let-him-cook.jpg"), font_family: Some("'Lobster', cursive"), luck_bonus: 0, chance_denominator: 250 },
    // Uncommon
    Reward { name: "Lock In", value: 150, rarity: Rarity::Uncommon, icon: "fa-lock", image_url: Some("/images/rewards/lock-in.jpg"), font_family: Some("'Orbitron', sans-serif"), luck_bonus: 0, chance_denominator: 150 },
    Reward { name: "Bro Is Him", value: 125, rarity: Rarity::Uncommon, icon: "fa-person", image_url: Some("/images/rewards/bro-is-him.jpg"), font_family: Some("'Bebas Neue', cursive"), luck_bonus: 0, chance_denominator: 125 },
    Reward { name: "Absolute Cinema", value: 100, rarity: Rarity::Uncommon, icon: "fa-ticket", image_url: Some("/images/rewards/absolute-cinema.jpg"), font_family: Some("'Cinzel', serif"), luck_bonus: 0, chance_denominator: 100 },
    Reward { name: "We Got a Winner", value: 75, rarity: Rarity::Uncommon, icon: "fa-trophy", image_url: Some("/images/rewards/we-got-a-winner.jpg"), font_family: Some("'Lobster', cursive"), luck_bonus: 0, chance_denominator: 75 },
    Reward { name: "A Refreshing Water", value: 25, rarity: Rarity::Uncommon, icon: "fa-glass-water", image_url: Some("/images/rewards/water.jpg"), font_family: Some("'Jost', sans-serif"), luck_bonus: 10, chance_denominator: 70 },
    Reward { name: "Sus", value: 60, rarity: Rarity::Uncommon, icon: "fa-user-secret", image_url: Some("/images/rewards/sus.jpg"), font_family: Some("'Creepster', cursive"), luck_bonus: 0, chance_denominator: 60 },
    Reward { name: "Nah I'd Win", value: 50, rarity: Rarity::Uncommon, icon: "fa-khanda", image_url: Some("/images/rewards/nah-id-win.jpg"), font_family: Some("'Jost', sans-serif"), luck_bonus: 0, chance_denominator: 50 },
    // Common
    Reward { name: "Bro Is Cooked", value: 20, rarity: Rarity::Common, icon: "fa-fire-burner", image_url: Some("/images/rewards/bro-is-cooked.jpg"), font_family: Some("'Rubik', sans-serif"), luck_bonus: 0, chance_denominator: 10 },
    Reward { name: "Skill Issue", value: 15, rarity: Rarity::Common, icon: "fa-gamepad", image_url: Some("/images/rewards/skill-issue.jpg"), font_family: Some("'Press Start 2P', cursive"), luck_bonus: 0, chance_denominator: 10 },
    Reward { name: "Bro Really Thought", value: 10, rarity: Rarity::Common, icon: "fa-face-thinking", image_url: Some("/images/rewards/bro-really-thought.jpg"), font_family: Some("'Jost', sans-serif"), luck_bonus: 0, chance_denominator: 10 },
    Reward { name: "NOBODY CARES", value: 5, rarity: Rarity::Common, icon: "fa-ear-listen", image_url: Some("/images/rewards/nobody-cares.jpg"), font_family: Some("'Bebas Neue', cursive"), luck_bonus: 0, chance_denominator: 10 },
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
    ShopItem { id: "water", name: "Refreshing Water", description: "+10 Luck", price: 10, luck_bonus: 10, roll_speed_bonus: 0, icon: "fa-glass-water" },
    ShopItem { id: "coke", name: "Can of Coke", description: "+20 Luck", price: 20, luck_bonus: 20, roll_speed_bonus: 0, icon: "fa-mug-saucer" },
    ShopItem { id: "watermelon", name: "Juicy Watermelon", description: "+100 Luck", price: 100, luck_bonus: 100, roll_speed_bonus: 0, icon: "fa-seedling" },
    // New Items
    ShopItem { id: "speed_potion", name: "Speed Potion", description: "+10% Roll Speed", price: 10, luck_bonus: 0, roll_speed_bonus: 10, icon: "fa-flask-vial" },
    ShopItem { id: "sasas", name: "Sasas", description: "+100% Roll Speed", price: 50, luck_bonus: 0, roll_speed_bonus: 100, icon: "fa-bolt" },
    ShopItem { id: "lao_gan_ma", name: "Lao Gan Ma", description: "+100% Speed, +1000 Luck", price: 1000, luck_bonus: 1000, roll_speed_bonus: 100, icon: "fa-pepper-hot" },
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

fn perform_roll(luck: u32, is_bonus_roll: bool) -> Reward {
    let current_luck = if is_bonus_roll { luck * 2 } else { luck };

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

fn try_get_custom_reward(player: &mut Player, base_rarity: Rarity) -> Option<(Reward, (CustomRewardTemplate, i32))> {
    let active_customs: Vec<_> = player
        .custom_rewards
        .iter()
        .filter(|r| r.active && r.rarity == base_rarity)
        .collect();

    if !active_customs.is_empty() && rand::thread_rng().gen_range(0..100) < 30 {
        let idx = rand::thread_rng().gen_range(0..active_customs.len());
        let custom = active_customs[idx].clone();
        let value = custom.generate_value();

        let found_reward = FoundReward {
            id: Uuid::new_v4().to_string(),
            locked: false,
            name: custom.name.clone(),
            value,
            rarity: custom.rarity,
            icon: "fa-star".to_string(),
            is_custom: true,
            image_url: Some(custom.image_url.clone()),
            font_family: None,
            chance_denominator: 0,
        };
        player.inventory.push(found_reward);
        player.coins += value;

        let display_reward = Reward { name: "Custom Reward Found!", value, rarity: custom.rarity, icon: "fa-star", image_url: None, font_family: None, luck_bonus: 0, chance_denominator: 0 };
        return Some((display_reward, (custom, value)));
    }

    None
}

pub fn play_round_with_custom(
    player: &mut Player,
) -> Option<(Reward, Option<(CustomRewardTemplate, i32)>)> {
    if player.coins < ROLL_COST {
        return None;
    }
    player.coins -= ROLL_COST;
    player.roll_count += 1;

    let is_bonus_roll = player.roll_count % 10 == 0;
    let base_reward = perform_roll(player.luck, is_bonus_roll);

    // Try to substitute with a custom reward of the same rarity
    if let Some(custom_result) = try_get_custom_reward(player, base_reward.rarity) {
        let (reward, custom_data) = custom_result;
        return Some((reward, Some(custom_data)));
    }

    // If no custom reward was chosen, grant the base reward
    player.coins += base_reward.value;
    player.luck += base_reward.luck_bonus;
    player.inventory.push(FoundReward {
        id: Uuid::new_v4().to_string(),
        locked: false,
        name: base_reward.name.to_string(),
        value: base_reward.value,
        rarity: base_reward.rarity,
        icon: base_reward.icon.to_string(),
        is_custom: false,
        image_url: base_reward.image_url.map(|s| s.to_string()),
        font_family: base_reward.font_family.map(|s| s.to_string()),
        chance_denominator: base_reward.chance_denominator,
    });

    Some((base_reward, None))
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
    player.inventory.retain(|reward| {
        !reward_ids.contains(&reward.id) || reward.locked
    });
}
