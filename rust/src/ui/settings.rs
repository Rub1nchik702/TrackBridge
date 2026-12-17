use super::*;

impl Desktop {
    pub(super) fn moderation(&mut self, ui: &mut Ui) {
        ui.add_enabled_ui(!self.v.running,|ui|{
        ui.horizontal(|ui|{ui.label(self.t("Лимит минут (0 — без лимита)","Limit in minutes (0 for unlimited)"));ui.add(DragValue::new(&mut self.minutes).range(0..=1440));});
        let explicit_label=self.t("Запретить Explicit","Block explicit tracks");ui.checkbox(&mut self.explicit,explicit_label);
        let dup_label=self.t("Запретить дубликаты в очереди","Block duplicate tracks in queue");ui.checkbox(&mut self.block_duplicates,dup_label);
        ui.add_space(10.);
        ui.horizontal(|ui| {
            ui.label(self.t("Лимит на зрителя","Viewer limit"));
            ui.add(DragValue::new(&mut self.viewer_limit).range(1..=100));
            ui.label(self.t("треков за","tracks per"));
            ui.add(DragValue::new(&mut self.viewer_window).range(1..=1440));
            ui.label(self.t("минут","minutes"));
        });
        ui.columns(2,|cols|{for(i,col)in cols.iter_mut().enumerate(){col.strong(if i==0{self.t("Запрещённые треки","Blocked tracks")}else{self.t("Запрещённые исполнители","Blocked artists")});col.label(self.t("По одному на строку","One per line"));col.add(TextEdit::multiline(&mut self.rules[i]).desired_rows(12).desired_width(f32::INFINITY));}});
        let unsaved = self.minutes != n(&self.v.prefs, "maxTrackMinutes")
            || self.explicit != b(&self.v.prefs, "blockExplicit")
            || self.block_duplicates != self.v.prefs["blockDuplicates"].as_bool().unwrap_or(true)
            || self.viewer_limit != n(&self.v.prefs, "viewerTrackLimit")
            || self.viewer_window != n(&self.v.prefs, "viewerWindowMinutes")
            || self.rules[0] != s(&self.v.prefs, "blockedTracks")
            || self.rules[1] != s(&self.v.prefs, "blockedArtists");
        ui.horizontal(|ui| {
            if ui.button(self.t("Сохранить правила","Save rules")).clicked(){self.send(Cmd::Set(json!({"viewerTrackLimit":self.viewer_limit,"viewerWindowMinutes":self.viewer_window,"maxTrackMinutes":self.minutes,"blockExplicit":self.explicit,"blockDuplicates":self.block_duplicates,"blockedTracks":self.rules[0],"blockedArtists":self.rules[1]})));}
            if unsaved {
                ui.colored_label(Color32::LIGHT_YELLOW, self.t("Есть несохранённые изменения", "Unsaved changes"));
            }
        });
    });
    }
    pub(super) fn provider_link(&self, ui: &mut Ui, spotify: bool) {
        let (label, url) = if spotify {
            (
                "Spotify Developer Dashboard",
                "https://developer.spotify.com/dashboard",
            )
        } else {
            (
                "Twitch Developer Console",
                "https://dev.twitch.tv/console/apps",
            )
        };
        ui.scope(|ui| {
            ui.visuals_mut().override_text_color = None;
            ui.hyperlink_to(label, url);
        });
    }

    pub(super) fn provider_help(&self, ui: &mut Ui, spotify: bool) {
        if spotify {
            ui.label(self.t(
                "Создайте приложение в Spotify Developer Dashboard, выберите Web API и добавьте этот адрес в Redirect URIs.",
                "Create an app in Spotify Developer Dashboard, select Web API, and add this address to Redirect URIs.",
            ));
            ui.horizontal_wrapped(|ui| {
                ui.monospace(crate::api::SPOTIFY_REDIRECT_URI);
                if ui
                    .small_button(self.t("Копировать адрес", "Copy address"))
                    .clicked()
                {
                    ui.ctx()
                        .copy_text(crate::api::SPOTIFY_REDIRECT_URI.to_owned());
                }
            });
            ui.label(self.t(
                "Вставьте Client ID приложения. В браузере разрешите доступ аккаунту Spotify Premium, с которого будете воспроизводить музыку.",
                "Paste the app’s Client ID. In your browser, authorize the Spotify Premium account you’ll use for playback.",
            ));
            ui.small(self.t(
                "Если Spotify требует добавить пользователя, добавьте аккаунт в Users and Access.",
                "If Spotify requires an allowed user, add the account under Users and Access.",
            ));
        } else {
            ui.label(self.t(
                "Войдите как владелец канала и зарегистрируйте приложение типа Public. Если форма требует OAuth Redirect URL, добавьте http://localhost:43821.",
                "Sign in as the channel owner and register a Public app. If the form requires an OAuth Redirect URL, add http://localhost:43821.",
            ));
            ui.label(self.t(
                "Откройте Manage, вставьте Client ID и нажмите «Подключить». В окне TrackBridge нажмите «Показать код», затем введите его на странице Twitch и разрешите доступ.",
                "Open Manage, paste the Client ID, and select Connect. Select Show code in TrackBridge, then enter it on Twitch and approve access.",
            ));
        }
    }

    fn connection_help(&self, ui: &mut Ui) {
        ui.heading(self.t("Подключение", "Connections"));
        ui.horizontal_wrapped(|ui| {
            self.provider_link(ui, false);
            self.provider_link(ui, true);
        });
        CollapsingHeader::new(self.t(
            "Как подключить Twitch и Spotify",
            "How to connect Twitch and Spotify",
        ))
        .id_salt("connection-help")
        .show(ui, |ui| {
            ui.strong("Twitch");
            self.provider_help(ui, false);
            ui.add_space(6.);
            ui.strong("Spotify");
            self.provider_help(ui, true);
        });
        ui.add_space(8.);
    }

    pub(super) fn connect_account(&mut self, ui: &mut Ui, index: usize, wizard: bool) {
        let name = ["Twitch", "Spotify"][index];
        let key = ["twitchId", "spotifyId"][index];
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{name} Client ID"));
            ui.text_edit_singleline(&mut self.ids[index]);
            let connect = self.t("Подключить", "Connect");
            if ui
                .add_enabled(!self.ids[index].trim().is_empty(), Button::new(connect))
                .clicked()
            {
                let ids = if wizard {
                    json!({(key):self.ids[index].trim()})
                } else {
                    json!({"twitchId":self.ids[0].trim(),"spotifyId":self.ids[1].trim()})
                };
                self.setup_error = None;
                let cancel = Arc::new(AtomicBool::new(false));
                self.login = Some(cancel.clone());
                let (tx, rx) = mpsc::channel();
                self.auth_window = AuthWindow::new(rx);
                self.send(Cmd::Login(index == 1, ids, cancel, tx));
            }
            if self.v.account[index] {
                ui.label(self.t("Подключён", "Connected"));
            }
        });
    }

    pub(super) fn cancel_connection(&self, ui: &mut Ui) {
        if let Some(cancel) = &self.login
            && ui
                .button(self.t("Отменить подключение", "Cancel connection"))
                .clicked()
        {
            cancel.store(true, Ordering::Relaxed);
        }
    }

    pub(super) fn reward_controls(&mut self, ui: &mut Ui, wizard: bool) {
        ui.horizontal_wrapped(|ui| {
            let prompt = self.t("Выберите награду", "Select reward");
            let mut choice = None;
            let selected = &self.v.prefs["reward"];
            let label = self
                .v
                .rewards
                .iter()
                .find(|reward| &reward["id"] == selected)
                .map_or(prompt, |reward| s(reward, "title"));
            ComboBox::from_id_salt("reward")
                .selected_text(label)
                .show_ui(ui, |ui| {
                    for reward in &self.v.rewards {
                        if ui
                            .selectable_label(selected == &reward["id"], s(reward, "title"))
                            .clicked()
                        {
                            choice = Some(reward["id"].clone());
                        }
                    }
                });
            if let Some(choice) = choice {
                self.setup_error = None;
                self.set("reward", choice);
            }
            if ui
                .button(self.t("Обновить список", "Refresh rewards"))
                .clicked()
            {
                self.setup_error = None;
                if !wizard {
                    self.ids();
                }
                self.send(Cmd::Rewards);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if wizard {
                ui.label(self.t("Название и цена в баллах", "Name and cost in points"));
            }
            ui.text_edit_singleline(&mut self.title);
            ui.add(DragValue::new(&mut self.cost).range(1..=1_000_000_000));
            if ui
                .button(self.t("Создать награду", "Create reward"))
                .clicked()
            {
                self.setup_error = None;
                self.send(Cmd::Create(self.title.clone(), self.cost));
            }
        });
    }

    pub(super) fn settings(&mut self, ui: &mut Ui) {
        let en = self.lang == "en";
        ui.horizontal(|ui| {
            ui.label(self.t("Язык", "Language"));
            for (code, label) in [("ru", "Русский"), ("en", "English")] {
                if ui.selectable_label(self.lang == code, label).clicked() {
                    self.lang = code.into();
                    self.set("language", json!(code));
                    if let Some((_, open, quit)) = &self.tray {
                        open.set_text(self.t("Открыть", "Open"));
                        quit.set_text(self.t("Выйти", "Exit"));
                    }
                }
            }
        });
        ui.separator();
        self.connection_help(ui);
        ui.add_enabled_ui(!self.v.running && self.pending == 0, |ui| {
            self.connect_account(ui, 0, false);
            self.connect_account(ui, 1, false);
            if ui
                .button(self.t("Сохранить Client ID", "Save Client IDs"))
                .clicked()
            {
                self.ids();
            }
            ui.separator();
            self.reward_controls(ui, false);
        });
        self.cancel_connection(ui);
        ui.separator();
        for (k, ru, en) in [
            (
                "autoHidePlayed",
                "Скрывать сыгранные",
                "Automatically hide played requests",
            ),
            (
                "notifyQueued",
                "Сообщать в чат о добавлении трека",
                "Announce queued tracks in chat",
            ),
            ("votingEnabled", "Разрешить голосование", "Enable voting"),
            (
                "skipAutomatic",
                "Автоматический порог голосов",
                "Automatic vote threshold",
            ),
            (
                "requestSoundEnabled",
                "Сигнал при добавлении трека",
                "Play sound when queued",
            ),
        ] {
            let mut value = b(&self.v.prefs, k);
            if ui
                .add_enabled(
                    k != "skipAutomatic" || !self.v.running,
                    Checkbox::new(&mut value, self.t(ru, en)),
                )
                .changed()
            {
                self.set(k, json!(value))
            }
        }
        ui.horizontal(|ui| {
            ui.label(self.t(
                "Автовозврат при ожидании трека, мин",
                "Refund unselected tracks after (minutes)",
            ));
            ui.add(DragValue::new(&mut self.choice_minutes).range(0..=1440));
            ui.small(self.t("0 — выключить", "0 disables"));
            if ui
                .add_enabled(
                    self.choice_minutes != n(&self.v.prefs, "trackChoiceMinutes"),
                    Button::new(self.t("Применить", "Apply")),
                )
                .clicked()
            {
                self.set("trackChoiceMinutes", json!(self.choice_minutes));
            }
        });
        ui.small(self.t(
            "Срок считается с начала ожидания, в том числе для уже открытых заказов.",
            "The interval starts when selection is requested and applies to existing requests.",
        ));
        let votes_label = self.t("Ручной порог", "Manual votes");
        let votes_resp = ui.add_enabled(
            !self.v.running && !b(&self.v.prefs, "skipAutomatic"),
            Slider::new(&mut self.manual_votes, 1..=99).text(votes_label),
        );
        if (votes_resp.drag_stopped() || (votes_resp.changed() && !votes_resp.dragged()))
            && self.manual_votes != n(&self.v.prefs, "skipManualVotes")
        {
            self.set("skipManualVotes", json!(self.manual_votes));
        }
        let vol_label = self.t("Громкость", "Volume");
        let vol_resp = ui.add(Slider::new(&mut self.sound_volume, 0..=40).text(vol_label));
        if (vol_resp.drag_stopped() || (vol_resp.changed() && !vol_resp.dragged()))
            && self.sound_volume != n(&self.v.prefs, "requestSoundVolume")
        {
            self.set("requestSoundVolume", json!(self.sound_volume));
        }
        ui.horizontal(|ui| {
            if ui.button(self.t("Прослушать", "Preview sound")).clicked() {
                self.send(Cmd::Preview)
            }
            if ui
                .add_enabled(
                    !self.v.running,
                    Button::new(self.t("Выбрать аудио…", "Import audio…")),
                )
                .clicked()
                && let Some(path) = rfd::FileDialog::new().pick_file()
            {
                self.send(Cmd::Import(path))
            }
            if ui
                .add_enabled(
                    !self.v.running,
                    Button::new(self.t("Стандартный сигнал", "Default sound")),
                )
                .clicked()
            {
                self.set("requestSoundName", json!(""))
            }
            ui.label(s(&self.v.prefs, "requestSoundName"));
        });
        ui.separator();
        if self.tray.is_some()
            && ui
                .button(self.t("Свернуть в трей", "Minimize to tray"))
                .clicked()
        {
            ui.ctx().send_viewport_cmd(ViewportCommand::Visible(false));
        }
        ui.label(if en {
            "Spotify Premium is required."
        } else {
            "Для добавления в очередь нужен Spotify Premium."
        });
    }
    pub(super) fn journal(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button(self.t("Копировать", "Copy")).clicked() {
                ui.ctx()
                    .copy_text(self.log.iter().cloned().collect::<Vec<_>>().join("\n"))
            }
            if ui.button(self.t("Очистить", "Clear")).clicked() {
                self.log.clear()
            }
            let l = self.t("Автопрокрутка", "Auto-scroll");
            ui.checkbox(&mut self.scroll, l);
        });
        ScrollArea::vertical()
            .stick_to_bottom(self.scroll)
            .show(ui, |ui| {
                for line in &self.log {
                    ui.monospace(line);
                }
            });
    }
    pub(super) fn about(&mut self, ui: &mut Ui) {
        ui.heading(format!("TrackBridge {}", update::CURRENT));
        ui.label("Rub1nchik · Rust");
        for (label, url) in [
            (
                self.t("Репозиторий", "Repository"),
                "https://github.com/Rub1nchik702/TrackBridge",
            ),
            (
                self.t("Инструкция", "Setup guide"),
                if self.lang == "ru" {
                    "https://github.com/Rub1nchik702/TrackBridge/blob/main/docs/GUIDE.ru.md"
                } else {
                    "https://github.com/Rub1nchik702/TrackBridge/blob/main/docs/GUIDE.md"
                },
            ),
        ] {
            if ui.link(label).clicked() {
                let _ = open_url(url);
            }
        }
        if let Some(stage) = &self.stage {
            if ui
                .button(self.t("Установить обновление", "Install update"))
                .clicked()
                && confirm(self.t(
                    "Остановить приём и установить обновление?",
                    "Stop and install update?",
                ))
            {
                match update::launch(stage) {
                    Ok(()) => ui.ctx().send_viewport_cmd(ViewportCommand::Close),
                    Err(e) => self.record(e.to_string()),
                }
            }
        } else if ui
            .add_enabled(
                self.update_rx.is_none() && !self.preview,
                Button::new(self.t("Проверить обновления", "Check updates")),
            )
            .clicked()
        {
            self.check_updates()
        }
    }
}
