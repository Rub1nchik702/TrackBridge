use super::*;

impl Desktop {
    fn history_filters(&mut self, ui: &mut Ui) -> bool {
        let en = self.lang == "en";
        let hint = self.t(
            "Имя зрителя или название трека",
            "Viewer name or track title",
        );
        let all = self.t("Все статусы", "All statuses");
        let clear = self.t("Сбросить", "Clear");
        let previous_status = self.history_status;
        let mut query_changed = false;
        ui.horizontal_wrapped(|ui| {
            query_changed = ui
                .add(
                    TextEdit::singleline(&mut self.history_query)
                        .hint_text(hint)
                        .desired_width(252.),
                )
                .changed();
            ComboBox::from_id_salt("history-status")
                .width(190.)
                .selected_text(self.history_status.map_or(all, |status| status.label(en)))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.history_status, None, all);
                    for status in OrderStatus::ALL {
                        ui.selectable_value(
                            &mut self.history_status,
                            Some(status),
                            status.label(en),
                        );
                    }
                });
            if ui
                .add_enabled(
                    !self.history_query.is_empty() || self.history_status.is_some(),
                    Button::new(clear),
                )
                .clicked()
            {
                self.history_query.clear();
                self.history_status = None;
                query_changed = true;
            }
        });
        query_changed || previous_status != self.history_status
    }

    pub(super) fn table(&mut self, ui: &mut Ui, recent: bool) {
        let mut open_order = None;
        if !recent {
            let history = self.t("История", "History");
            let review = self.t("Требуют решения", "Needs review");
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.review, false, history);
                ui.selectable_value(&mut self.review, true, review);
            });
        }
        let review_tab = !recent && self.review;
        let history_tab = !recent && !review_tab;
        let filters_changed = history_tab && self.history_filters(ui);
        let query = if history_tab {
            self.history_query.trim().to_lowercase()
        } else {
            String::new()
        };
        let status_filter = if history_tab {
            self.history_status
        } else {
            None
        };
        let filtering = !query.is_empty() || status_filter.is_some();
        let mut filtered_selection = if filtering && !self.selected.is_empty() {
            self.v
                .orders
                .iter()
                .filter(|order| {
                    self.selected.contains(s(order, "id"))
                        && !b(order, "historyHidden")
                        && history_matches(order, &query, status_filter)
                })
                .map(|order| s(order, "id").to_owned())
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        ui.horizontal(|ui| {
            let can_hide = if filtering {
                !filtered_selection.is_empty()
            } else {
                !self.selected.is_empty()
            };
            if ui
                .add_enabled(
                    can_hide,
                    Button::new(self.t("Скрыть выбранные", "Hide selected")),
                )
                .clicked()
            {
                let ids = if filtering {
                    for id in &filtered_selection {
                        self.selected.remove(id);
                    }
                    std::mem::take(&mut filtered_selection)
                } else {
                    self.selected.drain().collect()
                };
                self.send(Cmd::Hide(ids));
            }
            if !self.v.demo
                && ui
                    .button(self.t("Очистить сыгранные", "Clear played"))
                    .clicked()
            {
                self.send(Cmd::Clean);
            }
        });

        let mut scroll = ScrollArea::new([true, !recent]).id_salt(("orders", recent, review_tab));
        let track_width = (ui.available_width() - 660.).clamp(146., 240.);
        if filters_changed {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        scroll.show(ui, |ui| {
            Grid::new(("rows", recent, review_tab))
                .striped(true)
                .spacing([14., 10.])
                .show(ui, |ui| {
                    for title in [
                        "",
                        self.t("Зритель", "Viewer"),
                        self.t("Трек", "Track"),
                        self.t("Статус", "Status"),
                        self.t("Время", "Time"),
                        "",
                    ] {
                        ui.strong(title);
                    }
                    ui.end_row();

                    let at = now();
                    let choice_minutes = n(&self.v.prefs, "trackChoiceMinutes");
                    let en = self.lang == "en";
                    let mut count = 0;
                    for order in self.v.orders.iter().rev() {
                        let review = needs_review(order);
                        if (review_tab && !review) || (!review_tab && b(order, "historyHidden")) {
                            continue;
                        }
                        if filtering && !history_matches(order, &query, status_filter) {
                            continue;
                        }
                        let id = s(order, "id");
                        let mut selected = self.selected.contains(id);
                        if ui
                            .push_id(id, |ui| ui.checkbox(&mut selected, ""))
                            .inner
                            .changed()
                        {
                            if selected {
                                self.selected.insert(id.into());
                            } else {
                                self.selected.remove(id);
                            }
                        }

                        let track = order_track(order);
                        let status = OrderStatus::from_order(order).label(en);
                        let status = match track_choice_deadline(order, choice_minutes) {
                            Some(deadline) => {
                                let seconds = deadline.saturating_sub(at).max(0);
                                format!("{status} · {}:{:02}", seconds / 60, seconds % 60).into()
                            }
                            None => std::borrow::Cow::Borrowed(status),
                        };
                        let details = review || self.v.demo;
                        let sense = if details {
                            Sense::click()
                        } else {
                            Sense::hover()
                        };
                        let mut clicked = false;
                        for (index, value) in
                            [s(order, "user"), track, status.as_ref(), s(order, "time")]
                                .into_iter()
                                .enumerate()
                        {
                            let label = Label::new(value).sense(sense).selectable(false);
                            let mut cell = if index == 1 {
                                ui.allocate_ui_with_layout(
                                    vec2(track_width, 18.),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.set_min_width(track_width);
                                        ui.add(label.truncate())
                                    },
                                )
                                .inner
                            } else {
                                ui.add(label)
                            };
                            if details {
                                cell = cell.on_hover_cursor(CursorIcon::PointingHand);
                            }
                            if index == 1 {
                                cell = cell.on_hover_text(value);
                            }
                            if index == 2 {
                                cell = cell.on_hover_text(crate::language::message(
                                    &self.lang,
                                    s(order, "note"),
                                ));
                            }
                            clicked |= cell.clicked();
                        }
                        if details {
                            clicked |= ui.small_button(self.t("Подробнее", "Details")).clicked();
                            if clicked {
                                open_order = Some(id.to_owned());
                            }
                        } else {
                            ui.label("");
                        }
                        ui.end_row();
                        count += 1;
                        if recent && count >= 8 {
                            break;
                        }
                    }
                    if count == 0 {
                        ui.label("—");
                        ui.label(if review_tab {
                            self.t("Нет заказов, требующих решения", "No requests need review")
                        } else if filtering {
                            self.t(
                                "По вашему запросу ничего не найдено",
                                "No requests match your filters",
                            )
                        } else {
                            self.t("Заказов пока нет", "No requests yet")
                        });
                        ui.end_row();
                    }
                });
        });
        if let Some(id) = open_order {
            self.review_card = Some(ReviewCard {
                id,
                track: None,
                error: None,
            });
        }
    }

    pub(super) fn show_review_card(&mut self, ctx: &Context) {
        let Some(mut card) = self.review_card.take() else {
            return;
        };
        let Some(order) = self.v.orders.iter().find(|order| order["id"] == card.id) else {
            return;
        };
        let needs_track = order["status"] == "needs_track";
        let review = needs_review(order);
        let timed_out = b(order, "choiceTimedOut");
        let status = OrderStatus::from_order(order).label(self.lang == "en");
        let deadline = track_choice_deadline(order, n(&self.v.prefs, "trackChoiceMinutes"));
        let seconds = deadline.map(|deadline| deadline.saturating_sub(now()).max(0));
        let channel = s(&self.v.prefs, "broadcaster");
        let same_channel = !channel.is_empty() && s(order, "broadcaster") == channel;
        let can_act = review && self.pending == 0 && same_channel && seconds != Some(0);
        let mut close = false;
        let mut command = None;
        let frame = Frame::popup(&ctx.style()).inner_margin(18);
        let modal = Modal::new(Id::new("order-review-card")).frame(frame).show(ctx, |ui| {
            let width = (ctx.screen_rect().width() - 64.).clamp(240., 560.);
            ui.set_width(width);
            ui.heading(if self.v.demo { self.t("Тестовый заказ", "Test request") }
                else { self.t("Спорный заказ", "Request review") });
            ui.horizontal_wrapped(|ui| {
                ui.strong(s(order, "user"));
                ui.label(status);
            });
            ui.separator();

            let input = s(order, "input");
            ui.horizontal_wrapped(|ui| {
                ui.strong(self.t("Исходная ссылка", "Original link"));
                if !input.is_empty() && ui.small_button(self.t("Копировать", "Copy")).clicked() {
                    ctx.copy_text(input.to_owned());
                }
            });
            ui.add(Label::new(if input.is_empty() { self.t("Ссылка не указана", "No link provided") } else { input })
                .wrap().selectable(true));

            ui.add_space(6.);
            ui.strong(self.t("Причина", "Reason"));
            let note = s(order, "note");
            if !note.is_empty() {
                ui.add(Label::new(crate::language::message(&self.lang, note)).wrap());
            } else if review {
                let reason = match s(order, "status") {
                    "needs_track" => self.t("Нужно уточнить, какой трек Spotify заказал зритель.", "Choose the Spotify track requested by the viewer."),
                    "uncertain" => self.t("Spotify не подтвердил добавление трека.", "Spotify did not confirm that the track was added."),
                    _ => self.t("Twitch не завершил обработку заказа.", "Twitch could not complete the request."),
                };
                ui.label(reason);
            } else {
                ui.label(status);
            }

            ui.add_space(6.);
            ui.strong(self.t("Оставшееся время", "Time remaining"));
            match seconds {
                Some(remaining) if remaining > 0 => {
                    ui.label(format!("{} {}:{:02}", self.t("До автовозврата", "Until automatic refund"), remaining / 60, remaining % 60));
                }
                Some(_) => {
                    ui.label(self.t("Время выбора истекло. Заказ передаётся на автовозврат.", "Selection time expired. The request is being sent for automatic refund."));
                }
                None if timed_out => {
                    ui.label(self.t("Срок выбора трека истёк.", "Track selection time expired."));
                }
                None if needs_track => {
                    ui.label(self.t("Автовозврат по таймеру отключён.", "Automatic refund timer is off."));
                }
                None => {
                    ui.label(self.t("Для этого заказа таймера нет.", "There is no timer for this request."));
                }
            }
            if review && !same_channel {
                ui.label(self.t("Для действий подключите Twitch-канал, на котором сделан заказ.", "Connect the Twitch channel that received this request to take action."));
            }

            ui.separator();
            if review && let Some(error) = &card.error {
                ui.colored_label(Color32::LIGHT_RED, crate::language::message(&self.lang, error));
            }
            if needs_track
                && let Some(candidates) = order["candidates"].as_array()
                && !candidates.is_empty()
            {
                ui.strong(self.t("Возможные совпадения в Spotify", "Suggested Spotify matches"));
                for candidate in candidates {
                    let uri = s(candidate, "uri");
                    let name = s(candidate, "name");
                    let artist = s(candidate, "artist");
                    if uri.is_empty() || name.is_empty() {
                        continue;
                    }
                    let dur_s = n(candidate, "duration_ms") / 1000;
                    let label = if artist.is_empty() {
                        if dur_s > 0 { format!("{name} ({}:{:02})", dur_s / 60, dur_s % 60) } else { name.to_owned() }
                    } else if dur_s > 0 {
                        format!("{artist} — {name} ({}:{:02})", dur_s / 60, dur_s % 60)
                    } else {
                        format!("{artist} — {name}")
                    };
                    ui.horizontal(|ui| {
                        if ui.add_enabled(can_act, Button::new(self.t("Выбрать", "Select"))).clicked() {
                            command = Some(Cmd::ChooseTrack(card.id.clone(), uri.to_owned()));
                        }
                        ui.add(Label::new(&label).truncate()).on_hover_text(&label);
                    });
                }
                ui.add_space(4.);
            }
            if needs_track && let Some(track) = &mut card.track {
                ui.label(self.t("Вставьте ссылку на трек Spotify. Действуют обычные правила модерации.", "Paste a Spotify track link. The usual moderation rules apply."));
                ui.add_enabled(can_act, TextEdit::singleline(track).desired_width(width)
                    .hint_text("https://open.spotify.com/track/…"));
                if self.v.demo && ui.add_enabled(can_act, Button::new(self.t("Подставить тестовую ссылку", "Use a sample link"))).clicked() {
                    *track = DEMO_TRACK_LINK.to_owned();
                }
                let valid = crate::orders::spotify(track).is_some();
                if ui.add_enabled(can_act && valid, Button::new(self.t("Передать в очередь заказов", "Submit for processing"))).clicked() {
                    command = Some(Cmd::ChooseTrack(card.id.clone(), track.clone()));
                }
            }
            ui.horizontal_wrapped(|ui| {
                if needs_track && card.track.is_none() && ui.add_enabled(can_act, Button::new(self.t("Указать трек", "Choose track"))).clicked() {
                    card.track = Some(String::new());
                }
                if review && !needs_track && !timed_out &&
                    ui.add_enabled(can_act, Button::new(self.t("Уже добавлен", "Already added"))).clicked() &&
                    confirm(self.t("Трек уже в Spotify? Подтвердить покупку?", "Track already in Spotify? Fulfill redemption?"))
                {
                    command = Some(Cmd::Resolve(card.id.clone(), true));
                }
                if review && ui.add_enabled(can_act, Button::new(self.t("Вернуть баллы", "Refund points"))).clicked() &&
                    confirm(self.t("Вернуть баллы зрителю?", "Refund this viewer?"))
                {
                    command = Some(Cmd::Resolve(card.id.clone(), false));
                }
                close = ui.button(self.t("Закрыть", "Close")).clicked();
            });
        });
        if let Some(command) = command {
            card.error = None;
            self.send(command);
        }
        if !close && !modal.should_close() {
            self.review_card = Some(card);
        }
    }
}
