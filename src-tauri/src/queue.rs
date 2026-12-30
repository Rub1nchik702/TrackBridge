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

struct QueueEntries<'a> {
    current: Option<&'a Value>,
    waiting: Vec<&'a Value>,
}

impl<'a> QueueEntries<'a> {
    fn collect(orders: &'a [Value], channel: &str, player: &Player) -> Self {
        let mut waiting = Vec::new();
        let mut current = None;
        for order in orders {
            if s(order, "broadcaster") != channel
                || b(order, "played")
                || b(order, "historyHidden")
                || !matches!(s(order, "status"), "done" | "queued")
            {
                continue;
            }
            if s(order, "id") == player.observed {
                current = Some(order);
            } else {
                waiting.push(order);
            }
        }
        // A delayed manual selection can enter Spotify after newer requests.
        waiting.sort_by_key(|order| n(order, "queuedAt"));
        Self { current, waiting }
    }
}

impl Queue {
    pub fn from_orders(orders: &[Value], channel: &str, player: &Player) -> Self {
        let entries = QueueEntries::collect(orders, channel, player);
        let mut queue = Self::default();
        if entries.current.is_some() {
            queue.current_id = player.observed.clone();
            queue.total_ms = remaining(player);
        }
        queue.waiting_ids.reserve(entries.waiting.len());
        for order in entries.waiting {
            queue.total_ms += duration(order);
            queue.waiting_ids.push(s(order, "id").to_owned());
        }
        queue
    }

    pub fn snapshot(p: &Profile, player: &Player) -> Self {
        Self::from_orders(p.orders(), s(&p.v, "broadcaster"), player)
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

    fn position(p: &Profile, player: &Player, message: &Value, en: bool) -> String {
        let user = s(message, "chatter_user_id");
        let name = s(message, "chatter_user_name");
        let channel = s(&p.v, "broadcaster");
        let mine = |order: &Value| same_viewer(order, user, name);
        let mut wait = remaining(player);
        let entries = QueueEntries::collect(p.orders(), channel, player);
        for (index, order) in entries.waiting.into_iter().enumerate() {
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
        if entries.current.is_some_and(mine) {
            return if en {
                "Your track is playing."
            } else {
                "Твой трек сейчас играет."
            }
            .into();
        }
        let pending = p.orders().iter().any(|order| {
            s(order, "broadcaster") == channel
                && mine(order)
                && (needs_review(order) || matches!(s(order, "status"), "pending" | "sending"))
        });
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
        let en = p.v["language"] == "en";
        let reply = if position {
            let login = s(message, "chatter_user_login");
            format!("@{login} {}", Queue::position(p, player, message, en))
        } else {
            Queue::snapshot(p, player).summary(en, intake)
        };
        api.chat(p, &reply)?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn chat_position_uses_the_same_visible_queue_and_timing_as_the_desk() {
        let p = Profile {
            dir: Default::default(),
            v: json!({"broadcaster":"a","orders":[
                {"id":"later","broadcaster":"a","userId":"2","status":"done","queuedAt":50,"trackDurationMs":60000},
                {"id":"current","broadcaster":"a","userId":"1","status":"done","queuedAt":10},
                {"id":"other","broadcaster":"b","userId":"2","status":"done","queuedAt":15},
                {"id":"hidden","broadcaster":"a","userId":"2","status":"done","queuedAt":20,"historyHidden":true},
                {"id":"played","broadcaster":"a","userId":"2","status":"done","queuedAt":25,"played":true},
                {"id":"first","broadcaster":"a","userId":"3","status":"queued","queuedAt":30,"trackDurationMs":90000},
                {"id":"review","broadcaster":"a","userId":"4","status":"needs_track"}
            ]}),
        };
        let mut player = Player::default();
        player.observed = "current".into();
        player.data = json!({"progress_ms":30000,"item":{"duration_ms":90000}});
        let queue = Queue::snapshot(&p, &player);
        assert_eq!(queue.waiting_ids, ["first", "later"]);
        assert_eq!(queue.total_ms, 210_000);
        let position = |user| Queue::position(&p, &player, &json!({"chatter_user_id":user}), true);
        assert_eq!(position("1"), "Your track is playing.");
        assert_eq!(position("2"), "Your next request is #2, about 3 min away.");
        assert_eq!(position("4"), "Your request is being reviewed.");
        assert_eq!(position("5"), "You have no upcoming requests.");
    }
}
