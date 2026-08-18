use actix_files::Files;
use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use rng_game::{play_round_with_custom, Player, CustomRewardTemplate, Rarity, BLANK_CARD_COST, get_all_rewards, get_shop_items, buy_item, toggle_lock_reward, delete_rewards};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tokio::time::{sleep, Duration};

struct AppState {
    player: Mutex<Player>,
}

#[derive(Serialize)]
struct GameState {
    coins: i32,
    luck: u32,
    roll_count: u32,
    roll_speed_buff: u32,
    message: Option<String>,
}

#[derive(Serialize)]
struct RollResult {
    reward_name: String,
    reward_value: i32,
    rarity: String,
    rarity_color: String,
    coins: i32,
    success: bool,
    icon: String,
    custom_name: Option<String>,
    custom_description: Option<String>,
    image_url: Option<String>,
    font_family: Option<String>,
    luck_bonus: u32,
    chance_denominator: u32,
    is_bonus_roll: bool,
}

#[derive(Deserialize)]
struct CreateCustomRewardRequest {
    name: String,
    description: String,
    image_url: String,
    rarity: String,
    min_value: i32,
    max_value: i32,
}

#[derive(Serialize)]
struct CustomRewardResponse {
    id: String,
    name: String,
    description: String,
    image_url: String,
    rarity: String,
    min_value: i32,
    max_value: i32,
    active: bool,
}

impl CustomRewardResponse {
    fn from(template: &CustomRewardTemplate) -> Self {
        Self {
            id: template.id.clone(),
            name: template.name.clone(),
            description: template.description.clone(),
            image_url: template.image_url.clone(),
            rarity: template.rarity.label().to_string(),
            min_value: template.min_value,
            max_value: template.max_value,
            active: template.active,
        }
    }
}

#[derive(Deserialize)]
struct DeleteCustomRewardRequest {
    id: String,
}

#[derive(Deserialize)]
struct BuyItemRequest {
    id: String,
}

#[derive(Deserialize)]
struct ToggleLockRequest {
    id: String,
}

#[derive(Deserialize)]
struct DeleteRewardsRequest {
    ids: Vec<String>,
}

async fn get_state(data: web::Data<AppState>) -> impl Responder {
    let player = data.player.lock().unwrap();
    HttpResponse::Ok().json(GameState {
        coins: player.coins,
        luck: player.luck,
        roll_speed_buff: player.roll_speed_buff,
        roll_count: player.roll_count,
        message: None,
    })
}

async fn roll(data: web::Data<AppState>) -> impl Responder {
    // Add a 1.5-second delay to simulate rolling
    sleep(Duration::from_millis(500)).await;

    let mut player = data.player.lock().unwrap();

    if let Some((reward, custom)) = play_round_with_custom(&mut player) {
        let is_bonus_roll = player.roll_count % 10 == 0;
        let (custom_name, custom_desc, image_url, font_family, luck_bonus, chance_denominator) = if let Some((custom_reward, _)) = custom {
            (Some(custom_reward.name), Some(custom_reward.description), Some(custom_reward.image_url), None, 0, 0)
        } else {
            (None, None, reward.image_url.map(|s| s.to_string()), reward.font_family.map(|s| s.to_string()), reward.luck_bonus, reward.chance_denominator)
        };

        HttpResponse::Ok().json(RollResult {
            reward_name: reward.name.to_string(),
            reward_value: reward.value,
            rarity: reward.rarity.label().to_string(),
            rarity_color: reward.rarity.color().to_string(),
            coins: player.coins,
            success: true,
            icon: reward.icon.to_string(),
            custom_name,
            custom_description: custom_desc,
            image_url,
            font_family,
            luck_bonus,
            chance_denominator,
            is_bonus_roll,
        })
    } else {
        HttpResponse::Ok().json(RollResult {
            reward_name: String::new(),
            reward_value: 0,
            rarity: String::new(),
            rarity_color: String::new(),
            coins: player.coins,
            success: false,
            icon: String::new(),
            custom_name: None,
            custom_description: None,
            image_url: None,
            font_family: None,
            luck_bonus: 0,
            chance_denominator: 0,
            is_bonus_roll: false,
        })
    }
}

async fn save(data: web::Data<AppState>) -> impl Responder {
    let player = data.player.lock().unwrap();
    match player.save() {
        Ok(_) => HttpResponse::Ok().json(GameState {
            coins: player.coins,
            luck: player.luck,
            roll_speed_buff: player.roll_speed_buff,
            roll_count: player.roll_count,
            message: Some("Progress saved!".to_string()),
        }),
        Err(_) => HttpResponse::InternalServerError().json(GameState {
            coins: player.coins,
            luck: player.luck,
            roll_speed_buff: player.roll_speed_buff,
            roll_count: player.roll_count,
            message: Some("Error: Could not save progress.".to_string()),
        }),
    }
}

async fn reset(data: web::Data<AppState>) -> impl Responder {
    let mut player = data.player.lock().unwrap();
    *player = Player::new();
    if let Err(_) = player.save() {
        // Optionally log this error
    }
    HttpResponse::Ok().json(GameState {
        coins: player.coins,
        luck: player.luck,
        roll_speed_buff: player.roll_speed_buff,
        roll_count: player.roll_count,
        message: Some("Game has been reset.".to_string()),
    })
}

async fn buy_blank_card(data: web::Data<AppState>) -> impl Responder {
    let mut player = data.player.lock().unwrap();
    if player.coins >= BLANK_CARD_COST {
        player.coins -= BLANK_CARD_COST;
        HttpResponse::Ok().json(GameState {
            coins: player.coins,
            luck: player.luck,
            roll_speed_buff: player.roll_speed_buff,
            roll_count: player.roll_count,
            message: Some("Blank card purchased! Ready to create your reward.".to_string()),
        })
    } else {
        HttpResponse::BadRequest().json(GameState {
            coins: player.coins,
            luck: player.luck,
            roll_speed_buff: player.roll_speed_buff,
            roll_count: player.roll_count,
            message: Some(format!(
                "Not enough coins! You need {} coins.",
                BLANK_CARD_COST
            )),
        })
    }
}

async fn create_custom_reward(
    data: web::Data<AppState>,
    req: web::Json<CreateCustomRewardRequest>,
) -> impl Responder {
    let mut player = data.player.lock().unwrap();
    
    let rarity = match req.rarity.as_str() {
        "Common" => Rarity::Common,
        "Uncommon" => Rarity::Uncommon,
        "Rare" => Rarity::Rare,
        "Epic" => Rarity::Epic,
        "Legendary" => Rarity::Legendary,
        "Mythic" => Rarity::Mythic,
        "Secret" => Rarity::Secret,
        "Challenged" => Rarity::Challenged,
        _ => return HttpResponse::BadRequest().finish(),
    };

    let id = format!("custom_{}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis());

    let template = CustomRewardTemplate::new(
        id,
        req.name.clone(),
        req.description.clone(),
        req.image_url.clone(),
        rarity,
        req.min_value,
        req.max_value,
    );

    if player.add_custom_reward(template.clone()) {
        if let Err(_) = player.save() {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to save reward"
            }));
        }
        HttpResponse::Ok().json(CustomRewardResponse::from(&template))
    } else {
        HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Reward already exists"
        }))
    }
}

async fn list_custom_rewards(data: web::Data<AppState>) -> impl Responder {
    let player = data.player.lock().unwrap();
    let rewards: Vec<_> = player
        .custom_rewards
        .iter()
        .map(|r| CustomRewardResponse::from(r))
        .collect();
    HttpResponse::Ok().json(rewards)
}

async fn delete_custom_reward(
    data: web::Data<AppState>,
    req: web::Json<DeleteCustomRewardRequest>,
) -> impl Responder {
    let mut player = data.player.lock().unwrap();
    if player.remove_custom_reward(&req.id) {
        if let Err(_) = player.save() {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to save after deletion"
            }));
        }
        HttpResponse::Ok().json(serde_json::json!({
            "message": "Reward deleted successfully"
        }))
    } else {
        HttpResponse::NotFound().json(serde_json::json!({
            "error": "Reward not found"
        }))
    }
}

async fn get_inventory(data: web::Data<AppState>) -> impl Responder {
    let player = data.player.lock().unwrap();
    HttpResponse::Ok().json(&player.inventory)
}

async fn all_rewards() -> impl Responder {
    let rewards = get_all_rewards();
    HttpResponse::Ok().json(rewards)
}

async fn shop_items() -> impl Responder {
    let items = get_shop_items();
    HttpResponse::Ok().json(items)
}

async fn purchase_item(
    data: web::Data<AppState>,
    req: web::Json<BuyItemRequest>,
) -> impl Responder {
    let mut player = data.player.lock().unwrap();
    match buy_item(&mut player, &req.id) {
        Ok(_) => HttpResponse::Ok().json(GameState {
            coins: player.coins,
            luck: player.luck,
            roll_speed_buff: player.roll_speed_buff,
            roll_count: player.roll_count,
            message: Some("Purchase successful!".to_string()),
        }),
        Err(e) => HttpResponse::BadRequest().json(GameState {
            coins: player.coins,
            luck: player.luck,
            roll_speed_buff: player.roll_speed_buff,
            roll_count: player.roll_count,
            message: Some(e.to_string()),
        }),
    }
}

async fn toggle_lock(
    data: web::Data<AppState>,
    req: web::Json<ToggleLockRequest>,
) -> impl Responder {
    let mut player = data.player.lock().unwrap();
    if toggle_lock_reward(&mut player, &req.id) {
        HttpResponse::Ok().finish()
    } else {
        HttpResponse::NotFound().finish()
    }
}

async fn delete_inventory_items(
    data: web::Data<AppState>,
    req: web::Json<DeleteRewardsRequest>,
) -> impl Responder {
    let mut player = data.player.lock().unwrap();
    delete_rewards(&mut player, &req.ids);
    // After deleting, we can just return the updated inventory
    HttpResponse::Ok().json(&player.inventory)
}


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🎲 Roll a Meme Server starting at http://localhost:8081");

    let app_state = web::Data::new(AppState {
        player: Mutex::new(Player::load()),
    });

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .route("/api/state", web::get().to(get_state))
            .route("/api/roll", web::post().to(roll))
            .route("/api/save", web::post().to(save))
            .route("/api/reset", web::post().to(reset))
            .route("/api/buy-blank-card", web::post().to(buy_blank_card))
            .route("/api/create-custom-reward", web::post().to(create_custom_reward))
            .route("/api/list-custom-rewards", web::get().to(list_custom_rewards))
            .route("/api/delete-custom-reward", web::post().to(delete_custom_reward))
            .route("/api/inventory", web::get().to(get_inventory))
            .route("/api/all-rewards", web::get().to(all_rewards))
            .route("/api/shop-items", web::get().to(shop_items))
            .route("/api/buy-item", web::post().to(purchase_item))
            .route("/api/inventory/toggle-lock", web::post().to(toggle_lock))
            .route("/api/inventory/delete", web::post().to(delete_inventory_items))
            .service(Files::new("/", "./static").index_file("index.html"))
    })
    .bind("127.0.0.1:8081")?
    .run()
    .await
}
