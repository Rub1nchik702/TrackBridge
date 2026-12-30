use crate::{api::Api, player::Player, profile::*};
use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Intake {
    #[default]
    Unknown,
    Open,
    Manual,
    Limit,
    Disabled,
}

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Queue {
    current_id: String,
    waiting_ids: Vec<String>,
    pub total_ms: i64,
}

fn duration(order: &Value) -> i64 {
    match n(order, "trackDurationMs") {
        ms if ms > 0 => ms,
        _ => 210_000,
    }
}

fn remaining(player: &Player) -> i64 {
    (n(&player.data["item"], "duration_ms") - n(&player.data, "progress_ms")).max(0)
}

impl Queue {
    pub fn from_orders(orders: &[Value], channel: &str, player: &Player) -> Self {
        let mut waiting = Vec::new();
        let mut queue = Self::default();
        for order in orders {
            if s(order, "broadcaster") != channel
                || b(order, "played")
                || b(order, "historyHidden")
                || !matches!(s(order, "status"), "done" | "queued")
            {
                continue;
            }
            if s(order, "id") == player.observed {
                queue.current_id = player.observed.clone();
                queue.total_ms += remaining(player);
            } else {
                waiting.push(order);
                queue.total_ms += duration(order);
            }
        }
        // A delayed manual selection can enter Spotify after newer requests.
        waiting.sort_by_key(|order| n(order, "queuedAt"));
        queue.waiting_ids = waiting.iter().map(|o| s(o, "id").to_owned()).collect();
        queue
    }

    pub fn snapshot(p: &Profile, player: &Player) -> Self {
        Self::from_orders(
            p.v["orders"].as_array().unwrap(),
            s(&p.v, "broadcaster"),
            player,
        )
    }

    fn summary(&self, en: bool, intake: Intake) -> String {
        let count = self.waiting_ids.len();
        let minutes = (self.total_ms + 59_999) / 60_000;
        let status = match (en, intake) {
            (true, Intake::Open) => "Requests open",
            (true, Intake::Limit) => "Queue limit reached",
            (true, Intake::Unknown) => "Request status unavailable",
            (true, _) => "Requests closed",
            (false, Intake::Open) => "Заказы открыты",
            (false, Intake::Limit) => "Пауза по лимиту",
            (false, Intake::Unknown) => "Статус заказов недоступен",
            (false, _) => "Заказы закрыты",
        };
        if en {
            format!("Up next: {count} · ~{minutes} min of requests left. {status}.")
        } else {
            format!("Следом: {count} · осталось ≈{minutes} мин заказов. {status}.")
        }
    }

    fn position(&self, p: &Profile, player: &Player, message: &Value, en: bool) -> String {
        let user = s(message, "chatter_user_id");
        let name = s(message, "chatter_user_name");
        let channel = s(&p.v, "broadcaster");
        let mine = |order: &Value| same_viewer(order, user, name);
        let mut wait = remaining(player);
        for (index, id) in self.waiting_ids.iter().enumerate() {
            let Some(i) = p.order_index(channel, id) else {
                continue;
            };
            let order = &p.v["orders"][i];
            if mine(order) {
                let position = index + 1;
                let minutes = (wait + 59_999) / 60_000;
                return if en {
                    format!("Your next request is #{position}, about {minutes} min away.")
                } else {
                    format!("Твой следующий заказ №{position}, ждать ≈{minutes} мин.")
                };
            }
            wait += duration(order);
        }
        let orders = p.v["orders"].as_array().unwrap();
        let mut pending = false;
        for order in orders {
            if s(order, "broadcaster") != channel || !mine(order) {
                continue;
            }
            if order["id"] == self.current_id {
                return if en {
                    "Your track is playing."
                } else {
                    "Твой трек сейчас играет."
                }
                .into();
            }
            pending |= needs_review(order) || matches!(s(order, "status"), "pending" | "sending");
        }
        match (en, pending) {
            (true, true) => "Your request is being reviewed.",
            (true, false) => "You have no upcoming requests.",
            (false, true) => "Твой заказ на проверке.",
            (false, false) => "У тебя нет треков в очереди.",
        }
        .into()
    }
}

#[derive(Default)]
pub struct QueueChat {
    last_queue: i64,
    last_position: i64,
}

impl QueueChat {
    pub fn handle(
        &mut self,
        api: &Api,
        p: &mut Profile,
        player: &Player,
        intake: Intake,
        message: &Value,
    ) -> Result<bool> {
        let text = s(&message["message"], "text").trim();
        let position = text.eq_ignore_ascii_case("!position");
        if !position && !text.eq_ignore_ascii_case("!queue") {
            return Ok(false);
        }
        let last = if position {
            &mut self.last_position
        } else {
            &mut self.last_queue
        };
        if message["broadcaster_user_id"] != p.v["broadcaster"]
            || s(message, "chatter_user_id").is_empty()
            || s(message, "message_id").is_empty()
            || now() - *last < 5
        {
            return Ok(true);
        }
        *last = now();
        let queue = Queue::snapshot(p, player);
        let en = p.v["language"] == "en";
        let reply = if position {
            let login = s(message, "chatter_user_login");
            format!("@{login} {}", queue.position(p, player, message, en))
        } else {
            queue.summary(en, intake)
        };
        api.chat(p, &reply)?;
        Ok(true)
    }
}
