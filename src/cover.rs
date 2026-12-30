use std::{sync::mpsc::Sender, time::Duration};
use eframe::egui;

pub struct Cover {
    pub id: u64,
    pub name: Option<String>,
    pub image: Option<([usize; 2], Vec<u8>)>,
}

pub fn fetch(id: u64, tx: Sender<Cover>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let dir = crate::store::file().parent().unwrap().join("covers");
        let cache = dir.join(format!("{id}.png"));
        let name_cache = dir.join(format!("{id}.txt"));
        let decode = |bytes: &[u8]| {
            let img = image::load_from_memory(bytes).ok()?.thumbnail(256, 256).to_rgba8();
            Some(([img.width() as usize, img.height() as usize], img.into_raw()))
        };
        let mut image = std::fs::read(&cache).ok().and_then(|b| decode(&b));
        let mut name = std::fs::read_to_string(&name_cache).ok().filter(|s| !s.trim().is_empty());
        if image.is_none() || name.is_none() {
            if let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() {
                rt.block_on(async {
                    let Ok(client) = reqwest::Client::builder().timeout(Duration::from_secs(15)).build() else { return; };
                    if name.is_none() {
                        let result = async {
                            let universe: serde_json::Value = client.get(format!("https://apis.roblox.com/universes/v1/places/{id}/universe"))
                                .send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
                            let uid = universe["universeId"].as_u64()?;
                            let games: serde_json::Value = client.get(format!("https://games.roblox.com/v1/games?universeIds={uid}"))
                                .send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
                            Some(games["data"].get(0)?["name"].as_str()?.trim().chars().take(120).collect::<String>())
                        }.await;
                        if let Some(value) = result.filter(|s| !s.is_empty()) {
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::fs::write(&name_cache,&value);
                            name = Some(value);
                        }
                    }
                    if image.is_none() {
                        let result = async {
                            let json: serde_json::Value = client.get(format!("https://thumbnails.roblox.com/v1/places/gameicons?placeIds={id}&returnPolicy=PlaceHolder&size=256x256&format=Png&isCircular=false"))
                                .send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
                            let url = url::Url::parse(json["data"].get(0)?["imageUrl"].as_str()?).ok()?;
                            let host = url.host_str()?;
                            if url.scheme() != "https" || !(host == "rbxcdn.com" || host.ends_with(".rbxcdn.com")) { return None; }
                            let response = client.get(url).send().await.ok()?.error_for_status().ok()?;
                            if response.content_length().is_some_and(|n| n > 4_000_000) { return None; }
                            let bytes = response.bytes().await.ok()?;
                            (bytes.len() <= 4_000_000).then_some(bytes)
                        }.await;
                        if let Some(bytes) = result {
                            image = decode(&bytes);
                            if image.is_some() {
                                let _ = std::fs::create_dir_all(&dir);
                                let _ = std::fs::write(&cache, bytes);
                            }
                        }
                    }
                });
            }
        }
        if image.is_some() || name.is_some() {
            let _ = tx.send(Cover { id, name, image });
            ctx.request_repaint();
        }
    });
}
