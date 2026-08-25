use actix_files::Files;
use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use rng_game::{
    apply_roll_outcome, buy_item, delete_rewards, get_all_rewards, get_shop_items,
    play_round_with_custom, toggle_lock_reward, CustomRewardTemplate, Player, Rarity, RollOutcome,
    BLANK_CARD_COST,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tokio::time::{sleep, Duration};

struct AppState {
    player: Mutex<Player>,
    is_rolling: AtomicBool,
}

#[derive(Serialize)]
struct GameState {
    coins: i32,
    luck: u32,
    roll_count: u32,
    roll_speed_buff: u32,
    message: Option<String>,
    pity_rare: u32,
    pity_epic: u32,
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
        pity_rare: player.pity_rare,
        pity_epic: player.pity_epic,
    })
}

async fn roll(data: web::Data<AppState>) -> impl Responder {
    // Try to start rolling. If already rolling, return a conflict error.
    if data
        .is_rolling
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return HttpResponse::Conflict().json(serde_json::json!({
            "success": false,
            "message": "A roll is already in progress."
        }));
    }

    // Simulate rolling delay
    sleep(Duration::from_millis(700)).await;

    let mut player = data.player.lock().unwrap();

    let roll_result = play_round_with_custom(&mut player);

    if let Some((reward, custom)) = roll_result {
        let outcome = if let Some((custom_template, value)) = custom.clone() {
            RollOutcome::Custom(reward.clone(), custom_template, value)
        } else {
            RollOutcome::Standard(reward.clone())
        };
        apply_roll_outcome(&mut player, outcome);
        let _ = player.save();

        let (custom_name, custom_desc, image_url, font_family, luck_bonus, chance_denominator) =
            if let Some((custom_reward, _)) = custom {
                (
                    Some(custom_reward.name),
                    Some(custom_reward.description),
                    Some(custom_reward.image_url),
                    None,
                    0,
                    0,
                )
            } else {
                (
                    None,
                    None,
                    reward.image_url.map(|s| s.to_string()),
                    reward.font_family.map(|s| s.to_string()),
                    reward.luck_bonus,
                    reward.chance_denominator,
                )
            };

        let response = HttpResponse::Ok().json(RollResult {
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
        });
        data.is_rolling.store(false, Ordering::SeqCst);
        return response;
    } else {
        let response = HttpResponse::Ok().json(RollResult {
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
        });
        data.is_rolling.store(false, Ordering::SeqCst);
        return response;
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
            pity_rare: player.pity_rare,
            pity_epic: player.pity_epic,
        }),
        Err(_) => HttpResponse::InternalServerError().json(GameState {
            coins: player.coins,
            luck: player.luck,
            roll_speed_buff: player.roll_speed_buff,
            roll_count: player.roll_count,
            message: Some("Error: Could not save progress.".to_string()),
            pity_rare: player.pity_rare,
            pity_epic: player.pity_epic,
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
        pity_rare: player.pity_rare,
        pity_epic: player.pity_epic,
    })
}

async fn buy_blank_card(data: web::Data<AppState>) -> impl Responder {
    let mut player = data.player.lock().unwrap();
    if player.coins >= BLANK_CARD_COST {
        player.coins -= BLANK_CARD_COST;
        match player.save() {
            Ok(_) => HttpResponse::Ok().json(GameState {
                coins: player.coins,
                luck: player.luck,
                roll_speed_buff: player.roll_speed_buff,
                roll_count: player.roll_count,
                message: Some("Blank card purchased! Ready to create your reward.".to_string()),
                pity_rare: player.pity_rare,
                pity_epic: player.pity_epic,
            }),
            Err(_) => HttpResponse::InternalServerError().json(serde_json::json!({
                "message": "Purchase applied but could not be saved."
            })),
        }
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
            pity_rare: player.pity_rare,
            pity_epic: player.pity_epic,
        })
    }
}

async fn create_custom_reward(
    data: web::Data<AppState>,
    req: web::Json<CreateCustomRewardRequest>,
) -> impl Responder {
    let mut player = data.player.lock().unwrap();

    if req.name.trim().is_empty()
        || req.name.chars().count() > 80
        || req.description.chars().count() > 240
        || req.min_value < 0
        || req.max_value < req.min_value
    {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Invalid reward details"
        }));
    }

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

    let id = format!(
        "custom_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    );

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
        Ok(_) => match player.save() {
            Ok(_) => HttpResponse::Ok().json(GameState {
                coins: player.coins,
                luck: player.luck,
                roll_speed_buff: player.roll_speed_buff,
                roll_count: player.roll_count,
                message: Some("Purchase successful!".to_string()),
                pity_rare: player.pity_rare,
                pity_epic: player.pity_epic,
            }),
            Err(_) => HttpResponse::InternalServerError().json(serde_json::json!({
                "message": "Purchase applied but could not be saved."
            })),
        },
        Err(e) => HttpResponse::BadRequest().json(GameState {
            coins: player.coins,
            luck: player.luck,
            roll_speed_buff: player.roll_speed_buff,
            roll_count: player.roll_count,
            message: Some(e.to_string()),
            pity_rare: player.pity_rare,
            pity_epic: player.pity_epic,
        }),
    }
}

async fn toggle_lock(
    data: web::Data<AppState>,
    req: web::Json<ToggleLockRequest>,
) -> impl Responder {
    let mut player = data.player.lock().unwrap();
    if toggle_lock_reward(&mut player, &req.id) {
        match player.save() {
            Ok(_) => HttpResponse::Ok().finish(),
            Err(_) => HttpResponse::InternalServerError().finish(),
        }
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
    match player.save() {
        Ok(_) => HttpResponse::Ok().json(&player.inventory),
        Err(_) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Failed to save inventory"
        })),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🎲 Roll a Meme Server starting at http://localhost:8081");

    let app_state = web::Data::new(AppState {
        player: Mutex::new(Player::load()),
        is_rolling: AtomicBool::new(false),
    });

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .route("/api/state", web::get().to(get_state))
            .route("/api/roll", web::post().to(roll))
            .route("/api/save", web::post().to(save))
            .route("/api/reset", web::post().to(reset))
            .route("/api/buy-blank-card", web::post().to(buy_blank_card))
            .route(
                "/api/create-custom-reward",
                web::post().to(create_custom_reward),
            )
            .route(
                "/api/list-custom-rewards",
                web::get().to(list_custom_rewards),
            )
            .route(
                "/api/delete-custom-reward",
                web::post().to(delete_custom_reward),
            )
            .route("/api/inventory", web::get().to(get_inventory))
            .route("/api/all-rewards", web::get().to(all_rewards))
            .route("/api/shop-items", web::get().to(shop_items))
            .route("/api/buy-item", web::post().to(purchase_item))
            .route("/api/inventory/toggle-lock", web::post().to(toggle_lock))
            .route(
                "/api/inventory/delete",
                web::post().to(delete_inventory_items),
            )
            .service(Files::new("/", "./static").index_file("index.html"))
    })
    .bind("127.0.0.1:8081")?
    .run()
    .await
}
