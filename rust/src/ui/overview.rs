use super::*;

impl Desktop {
    fn readiness_card(&mut self, ui: &mut Ui) {
        use CheckState::*;
        Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let t = |ru, en| self.t(ru, en);
            let checks = &self.v.readiness;
            let connected = t("Подключён", "Connected");
            let unchecked = t("Не проверено", "Unchecked");
            let check_on_start = t(
                "Проверяется при запуске приёма.",
                "Checked when reception starts.",
            );
            let retry = t("Ошибка проверки", "Check failed");
            let retry_hint = t(
                "Проверьте интернет и повторите попытку. Подробности в журнале.",
                "Check your connection and retry. See the event log for details.",
            );
            let storage_hint = t(
                "Проверьте доступ к папке data и перезапустите приложение.",
                "Check access to the data folder and restart the app.",
            );
            let reconnect = t("Требуется вход", "Sign-in required");
            let denied = t("Нет доступа", "Access denied");
            let no_account = t("Не подключён", "Disconnected");
            let twitch_hint = t(
                "Подключите Twitch в настройках.",
                "Connect Twitch in Settings.",
            );
            let spotify_hint = t(
                "Подключите аккаунт Spotify Premium в настройках.",
                "Connect your Spotify Premium account in Settings.",
            );
            let reward_hint = t(
                "Выберите или создайте награду в настройках.",
                "Select or create a reward in Settings.",
            );
            let twitch = match (self.v.account[0], checks.twitch) {
                (false, _) => (no_account, Some(twitch_hint)),
                (_, Ready) => (connected, None),
                (_, MissingPermissions) => (
                    t("Нет прав чата", "Missing chat permissions"),
                    Some(t(
                        "Переподключите Twitch и разрешите чтение и отправку сообщений.",
                        "Reconnect Twitch and allow chat read and write access.",
                    )),
                ),
                (_, Reconnect) => (reconnect, Some(twitch_hint)),
                (_, AccessDenied) => (denied, Some(twitch_hint)),
                (_, Storage) => (retry, Some(storage_hint)),
                (_, Unchecked) => (t("Вход выполнен", "Signed in"), Some(check_on_start)),
                _ => (retry, Some(retry_hint)),
            };
            let spotify = match (self.v.account[1], checks.spotify) {
                (false, _) => (no_account, Some(spotify_hint)),
                (_, Ready) => (connected, None),
                (_, Reconnect) => (reconnect, Some(spotify_hint)),
                (_, AccessDenied) => (
                    denied,
                    Some(t(
                        "Проверьте Premium и доступ аккаунта в Spotify Developer Dashboard.",
                        "Check Premium and account access in Spotify Developer Dashboard.",
                    )),
                ),
                (_, Storage) => (retry, Some(storage_hint)),
                (_, Unchecked) => (
                    t("Вход выполнен", "Signed in"),
                    Some(t(
                        "Нажмите «Проверить плеер», чтобы проверить доступ.",
                        "Select Check player to verify access.",
                    )),
                ),
                _ => (retry, Some(retry_hint)),
            };
            let reward = match (s(&self.v.prefs, "reward").is_empty(), checks.reward) {
                (true, _) => (t("Не выбрана", "Not selected"), Some(reward_hint)),
                (_, Ready) => (
                    t("Готова", "Ready"),
                    self.v
                        .rewards
                        .iter()
                        .find(|reward| reward["id"] == self.v.prefs["reward"])
                        .map(|reward| s(reward, "title")),
                ),
                (_, RewardUnavailable | AccessDenied) => (
                    t("Недоступна", "Unavailable"),
                    Some(t(
                        "Обновите список наград и выберите доступную для TrackBridge.",
                        "Refresh the reward list and select a reward TrackBridge can manage.",
                    )),
                ),
                (_, RewardSettings) => (
                    t("Проверьте правила", "Check settings"),
                    Some(t(
                        "В Twitch включите ввод текста и отключите пропуск очереди заявок.",
                        "In Twitch, require text input and disable skipping the request queue.",
                    )),
                ),
                (_, Reconnect) => (reconnect, Some(twitch_hint)),
                (_, Storage) => (retry, Some(storage_hint)),
                (_, Unchecked) => (t("Выбрана", "Selected"), Some(check_on_start)),
                _ => (retry, Some(retry_hint)),
            };
            let player = match (self.v.account[1], checks.player) {
                (false, _) => (
                    unchecked,
                    Some(t("Сначала подключите Spotify.", "Connect Spotify first.")),
                ),
                (_, Ready) => (t("Готов", "Ready"), Some(self.v.device.as_str())),
                (_, NoActivePlayer) => (
                    t("Нет устройства", "No active device"),
                    Some(t(
                        "Запустите музыку в Spotify и нажмите «Проверить плеер».",
                        "Play music in Spotify, then select Check player.",
                    )),
                ),
                (_, RestrictedPlayer) => (
                    t("Есть ограничения", "Device restricted"),
                    Some(t(
                        "Переключите воспроизведение на другое устройство Spotify.",
                        "Switch playback to another Spotify device.",
                    )),
                ),
                _ if matches!(checks.spotify, Reconnect | AccessDenied | Retry | Storage) => (
                    unchecked,
                    Some(t(
                        "Сначала восстановите доступ к Spotify.",
                        "Restore Spotify access first.",
                    )),
                ),
                _ => (
                    unchecked,
                    Some(t(
                        "Откройте Spotify и включите музыку.",
                        "Open Spotify and play music.",
                    )),
                ),
            };

            ui.strong(t("Готовность к приёму заказов", "Request readiness"));
            let hint_width = ui.available_width() - 84. - 164. - 2. * ui.spacing().item_spacing.x;
            Grid::new("readiness")
                .num_columns(3)
                .min_row_height(22.)
                .spacing([ui.spacing().item_spacing.x, 5.])
                .show(ui, |ui| {
                    for (name, (status, hint), state) in [
                        ("Twitch", twitch, checks.twitch),
                        ("Spotify", spotify, checks.spotify),
                        (t("Награда", "Reward"), reward, checks.reward),
                        (t("Плеер", "Player"), player, checks.player),
                    ] {
                        let status = if state == Ready {
                            RichText::new(status).color(GREEN)
                        } else {
                            RichText::new(status)
                        };
                        for (width, text) in [
                            (84., RichText::new(name).strong()),
                            (164., status),
                            (hint_width.max(80.), RichText::new(hint.unwrap_or_default())),
                        ] {
                            ui.allocate_ui_with_layout(
                                vec2(width, 20.),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.set_min_width(width);
                                    ui.add(Label::new(text).wrap());
                                },
                            );
                        }
                        ui.end_row();
                    }
                });
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !self.v.running && self.pending == 0,
                        Button::new(self.t("Мастер настройки", "Setup wizard")),
                    )
                    .on_disabled_hover_text(if self.v.running {
                        self.t(
                            "Перед настройкой остановите приём заказов.",
                            "Stop reception before changing setup.",
                        )
                    } else {
                        self.t(
                            "Дождитесь окончания текущего действия.",
                            "Wait for the current action to finish.",
                        )
                    })
                    .clicked()
                {
                    self.setup_step = Some(SetupStep::first_incomplete(&self.v));
                    self.setup_error = None;
                }
                if ui
                    .button(self.t("Открыть настройки", "Open settings"))
                    .clicked()
                {
                    self.page = 4;
                }
                if ui
                    .add_enabled(
                        self.pending == 0 && self.v.account[1],
                        Button::new(self.t("Проверить плеер", "Check player")),
                    )
                    .clicked()
                {
                    self.send(Cmd::Check);
                }
            });
        });
    }

    fn demo_overview(&mut self, ui: &mut Ui) {
        Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.heading(self.t("Демо-режим", "Demo mode"));
            ui.label(self.t(
                "Выберите сценарий, чтобы попробовать работу с тестовыми заказами.",
                "Choose a scenario to practice with test requests.",
            ));
            ui.horizontal_wrapped(|ui| {
                for (scenario, label) in [
                    (
                        DemoScenario::Success,
                        self.t("Успешный заказ", "Successful request"),
                    ),
                    (
                        DemoScenario::Refund,
                        self.t("Возврат баллов", "Points refund"),
                    ),
                    (
                        DemoScenario::ChooseTrack,
                        self.t("Ручной выбор трека", "Manual track selection"),
                    ),
                ] {
                    if ui
                        .add_enabled(self.pending == 0, Button::new(label))
                        .clicked()
                    {
                        self.send(Cmd::RunDemo(scenario));
                    }
                }
            });
            if ui
                .add_enabled(
                    self.pending == 0,
                    Button::new(self.t("Выйти из демо", "Exit demo")),
                )
                .clicked()
            {
                self.send(Cmd::ExitDemo);
            }
        });
        ui.add_space(16.);
        ui.heading(self.t("Тестовые заказы", "Test requests"));
        self.table(ui, true);
    }

    fn setup_wizard(&mut self, ui: &mut Ui, step: SetupStep) {
        use SetupStep::*;
        let index = step as usize;
        let labels = [
            "Twitch",
            "Spotify",
            self.t("Награда", "Reward"),
            self.t("Плеер", "Player"),
        ];
        let busy = self.pending > 0;
        let mut complete = step.complete(&self.v);
        if index < 2 {
            let key = ["twitchId", "spotifyId"][index];
            complete &= self.ids[index].trim() == s(&self.v.prefs, key);
        }

        Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.heading(self.t("Мастер настройки", "Setup wizard"));
            ui.horizontal_wrapped(|ui| {
                for (i, label) in labels.into_iter().enumerate() {
                    let text = RichText::new(format!("{}. {label}", i + 1));
                    ui.label(if i == index { text.strong().color(GREEN) } else { text });
                }
            });
            ui.separator();
            ui.add_enabled_ui(!busy, |ui| {
                match step {
                    Twitch | Spotify => {
                        self.provider_link(ui, step == Spotify);
                        self.provider_help(ui, step == Spotify);
                        self.connect_account(ui, index, true);
                        if step == Twitch && self.v.account[0] && !step.complete(&self.v) {
                            ui.label(self.t("Переподключите Twitch и разрешите чтение и отправку сообщений чата.",
                                "Reconnect Twitch and allow chat read and write access."));
                        }
                    }
                    Reward => {
                        ui.label(self.t(
                            "Выберите доступную TrackBridge награду или создайте новую. Затем проверьте, что она принимает ссылку и сохраняет покупку в очереди заявок.",
                            "Select a reward TrackBridge can manage or create one. Then verify that it accepts a link and keeps the redemption in the request queue.",
                        ));
                        self.reward_controls(ui, true);
                        if ui.add_enabled(!s(&self.v.prefs, "reward").is_empty(),
                            Button::new(self.t("Проверить награду", "Check reward"))).clicked() {
                            self.setup_error = None;
                            self.send(Cmd::CheckReward);
                        }
                    }
                    Player => {
                        ui.label(self.t("Откройте Spotify и запустите музыку на устройстве, которое будет использоваться в эфире.",
                            "Open Spotify and play music on the device you’ll use on stream."));
                        if ui.button(self.t("Проверить плеер и настройки", "Check player and settings")).clicked() {
                            self.setup_error = None;
                            self.send(Cmd::CheckSetup);
                        }
                        if complete {
                            ui.colored_label(GREEN, self.t("Всё готово. Приём можно запустить на «Обзоре».",
                                "You’re ready. You can start reception from Overview."));
                            if !self.v.device.is_empty() { ui.label(&self.v.device); }
                        }
                    }
                }
            });
            self.cancel_connection(ui);
            if busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(self.t("Ожидание результата…", "Waiting for result…"));
                });
            } else if let Some(error) = &self.setup_error {
                ui.colored_label(Color32::LIGHT_RED, crate::language::message(&self.lang, error));
                let repair = SetupStep::first_incomplete(&self.v);
                if (repair as usize) < index
                    && ui.button(self.t("Вернуться к нужному шагу", "Go to the step that needs attention")).clicked() {
                    self.setup_step = Some(repair);
                    self.setup_error = None;
                }
            } else if complete && step != Player {
                ui.colored_label(GREEN, self.t("Шаг выполнен", "Step complete"));
            }
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(!busy, Button::new(self.t("Закрыть мастер", "Close wizard"))).clicked() {
                    self.setup_step = None;
                }
                if index > 0 && ui.add_enabled(!busy, Button::new(self.t("Назад", "Back"))).clicked() {
                    self.setup_step = Some(SetupStep::ALL[index - 1]);
                    self.setup_error = None;
                }
                let next = if step == Player { self.t("Готово", "Finish") } else { self.t("Далее", "Next") };
                if ui.add_enabled(complete && !busy, Button::new(next)).clicked() {
                    self.setup_step = SetupStep::ALL.get(index + 1).copied();
                    self.setup_error = None;
                }
            });
        });
    }

    pub(super) fn overview(&mut self, ui: &mut Ui) {
        if self.v.demo {
            self.demo_overview(ui);
            return;
        }
        if let Some(step) = self.setup_step {
            self.setup_wizard(ui, step);
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.pending == 0,
                    Button::new(if self.v.running {
                        self.t("Остановить", "Stop")
                    } else {
                        self.t("Запустить", "Start")
                    }),
                )
                .clicked()
            {
                self.send(if self.v.running {
                    Cmd::Stop
                } else {
                    Cmd::Start
                })
            }
            if ui
                .add_enabled(
                    !self.v.running && self.pending == 0,
                    Button::new(self.t("Демо-режим", "Demo mode")),
                )
                .on_disabled_hover_text(self.t(
                    "Для входа в демо остановите приём заказов.",
                    "Stop reception before entering demo mode.",
                ))
                .clicked()
            {
                self.send(Cmd::EnterDemo);
            }
        });
        ui.add_space(10.);
        self.readiness_card(ui);
        ui.add_space(16.);
        Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(ui.available_width() - 20.);
            ui.horizontal(|ui| {
                if let Some(art) = &self.art {
                    ui.image((art.id(), vec2(80., 80.)));
                }
                ui.vertical(|ui| {
                    let item = &self.v.player["item"];
                    ui.strong(if s(item, "name").is_empty() {
                        self.t("Нет текущего трека", "No current track")
                    } else {
                        s(item, "name")
                    });
                    ui.label(
                        item["artists"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|v| s(v, "name"))
                            .collect::<Vec<_>>()
                            .join(", "),
                    );
                    let duration = n(item, "duration_ms");
                    if duration > 0 {
                        ui.add(
                            ProgressBar::new(
                                n(&self.v.player, "progress_ms") as f32 / duration as f32,
                            )
                            .desired_width(280.),
                        );
                    }
                })
            });
            ui.separator();
            let viewers = self
                .v
                .viewers
                .map(|v| v.to_string())
                .unwrap_or_else(|| "—".into());
            ui.label(format!("{} · {}", self.t("Зрители", "Viewers"), viewers));
            if !b(&self.v.prefs, "votingEnabled") {
                ui.label(self.t("Голосование отключено", "Voting disabled"));
            } else if self.v.threshold == 0 {
                ui.label(self.t(
                    "Порог определится при первом голосе",
                    "The first vote sets the threshold",
                ));
            } else {
                ui.label(format!(
                    "{} · {} / {}",
                    self.t("Голоса", "Votes"),
                    self.v.votes,
                    self.v.threshold
                ));
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(self.v.running, Button::new(self.t("Пропустить", "Skip")))
                    .clicked()
                {
                    self.send(Cmd::Skip)
                }
                if ui
                    .add_enabled(
                        self.v.running,
                        Button::new(self.t("Сбросить голоса", "Reset votes")),
                    )
                    .clicked()
                {
                    self.send(Cmd::Reset)
                }
            });
        });
        let count = self.v.orders.iter().filter(|o| needs_review(o)).count();
        if count > 0
            && ui
                .button(format!(
                    "{} · {count}",
                    self.t("Требуют решения", "Needs review")
                ))
                .clicked()
        {
            self.page = 1;
            self.review = true;
            self.selected.clear();
        }
        ui.add_space(16.);
        ui.heading(self.t("Последние заказы", "Recent requests"));
        self.table(ui, true)
    }
}
