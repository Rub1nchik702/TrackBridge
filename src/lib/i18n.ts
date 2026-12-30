import type { CheckState, Language, OrderStatusRaw } from '../types/trackbridge';

export interface Translations {
  nav: {
    live: string;
    moderation: string;
    settings: string;
    wizard: string;
    exitDemo: string;
  };
  titlebar: {
    statusTooltip: string;
    servicesTitle: string;
    servicesSubtitle: string;
    checkPlayer: string;
    openWizard: string;
    allReady: string;
    needsAttention: string;
    minimize: string;
    maximize: string;
    close: string;
  };
  services: {
    twitch: string;
    spotify: string;
    reward: string;
    player: string;
    states: Record<CheckState, { label: string; hint: string }>;
  };
  live: {
    nowPlaying: string;
    idleTitle: string;
    idleSubtitle: string;
    requestedBy: string;
    noDevice: string;
    liveOnAir: string;
    connecting: string;
    stopped: string;
    start: string;
    stop: string;
    demo: string;
    demoBanner: string;
    demoSuccess: string;
    demoRefund: string;
    demoChoose: string;
    exitDemo: string;
    skip: string;
    resetVotes: string;
    votingDisabled: string;
    firstVoteSets: string;
    viewers: string;
    upNext: string;
    history: string;
    emptyHistory: string;
    openRequests: string;
    closeRequests: string;
    keepClosed: string;
    intakeLimit: string;
    intakeManual: string;
    intakeDisabled: string;
    intakeUnknown: string;
    timeEstimate: string;
    searchPlaceholder: string;
    filterAll: string;
    selectAll: string;
    clearSelection: string;
    hideSelected: string;
    clearPlayed: string;
    markPlayed: string;
    emptyQueue: string;
    emptyFilter: string;
    manualLinkToggle: string;
    manualLinkPlaceholder: string;
    manualSubmit: string;
    manualSample: string;
    pickTitle: string;
    rememberChoiceHint: string;
    autoRefund: string;
    timerOff: string;
    timerExpired: string;
    sourceLink: string;
    pickBtn: string;
    refundBtn: string;
    alreadyAddedBtn: string;
    wrongChannel: string;
    explicitTag: string;
    noCandidates: string;
  };
  orderStatus: Record<OrderStatusRaw | 'played', string>;
  moderation: {
    title: string;
    subtitle: string;
    lockMsg: string;
    stopToEdit: string;
    unsavedMsg: string;
    save: string;
    discard: string;
    coreCard: string;
    lockedBadge: string;
    editableBadge: string;
    listsCard: string;
    blockDuplicates: string;
    blockDuplicatesHint: string;
    blockExplicit: string;
    blockExplicitHint: string;
    maxTrackMinutes: string;
    maxTrackMinutesHint: string;
    queueLimit: string;
    queueLimitOffHint: string;
    queueLimitReopenHint: string;
    viewerQuota: string;
    viewerQuotaHint: string;
    tracksUnit: string;
    minutesUnit: string;
    blockedTracks: string;
    blockedTracksHint: string;
    blockedTracksPlaceholder: string;
    blockedArtists: string;
    blockedArtistsHint: string;
    blockedArtistsPlaceholder: string;
    savedToast: string;
  };
  settings: {
    title: string;
    subtitle: string;
    lockMsg: string;
    stopToEdit: string;
    connectionsCard: string;
    chatVotingCard: string;
    soundCard: string;
    twitchId: string;
    spotifyId: string;
    connect: string;
    cancelConnect: string;
    connected: string;
    notConnected: string;
    saveIds: string;
    redirectUri: string;
    copy: string;
    devPortalTwitch: string;
    devPortalSpotify: string;
    premiumNote: string;
    rewardLabel: string;
    noRewardSelected: string;
    refreshRewards: string;
    createRewardPlaceholder: string;
    createRewardCost: string;
    createRewardBtn: string;
    notifyQueued: string;
    notifyQueuedHint: string;
    autoHidePlayed: string;
    autoHidePlayedHint: string;
    trackChoiceMinutes: string;
    trackChoiceHint: string;
    apply: string;
    votingEnabled: string;
    votingEnabledHint: string;
    skipAutomatic: string;
    skipAutomaticHint: string;
    skipManualVotes: string;
    votesUnit: string;
    soundEnabled: string;
    soundEnabledHint: string;
    soundVolume: string;
    previewSound: string;
    importSound: string;
    defaultSound: string;
    builtinSoundActive: string;
    devTitle: string;
    licenseLink: string;
    checkUpdates: string;
    checkingUpdates: string;
    installUpdate: string;
    minimizeTray: string;
    openJournal: string;
    repoLink: string;
    guideLink: string;
    firstRunSteps: string[];
  };
  wizard: {
    title: string;
    subtitle: string;
    installHint: string;
    installGuide: string;
    setupNext: string;
    steps: {
      twitch: { title: string; desc: string; body: string };
      spotify: { title: string; desc: string; body: string };
      reward: { title: string; desc: string; body: string };
      player: { title: string; desc: string; body: string };
    };
    checkReward: string;
    checkPlayerAndSetup: string;
    jumpToAttention: string;
    back: string;
    next: string;
    finish: string;
    firstRequest: {
      title: string;
      idlePrompt: string;
      sendPrompt: string;
      watchNext: string;
      startTaking: string;
      stages: {
        received: string;
        matched: string;
        queued: string;
        confirmed: string;
      };
    };
  };
  modals: {
    journalTitle: string;
    journalSubtitle: string;
    autoScroll: string;
    copy: string;
    clear: string;
    close: string;
    journalEmpty: string;
    deviceTitle: string;
    deviceSubtitle: string;
    deviceShowCode: string;
    deviceHideCode: string;
    deviceCopyCode: string;
    deviceExpiresIn: string;
    deviceCancel: string;
    confirmCancel: string;
    confirmRefundTitle: string;
    confirmRefundBody: string;
    confirmRefundAction: string;
    confirmAddedTitle: string;
    confirmAddedBody: string;
    confirmAddedAction: string;
    confirmUpdateTitle: string;
    confirmUpdateBody: string;
    confirmUpdateAction: string;
    discardSlidersTitle: string;
    discardSlidersAction: string;
    unsavedSliders: string;
  };
  toasts: {
    copied: string;
    copyFailed: string;
    idsSaved: string;
    timeoutSaved: string;
    soundImported: string;
    soundReset: string;
    updateUpToDate: string;
    updateReady: string;
    logsCopied: string;
  };
}

export const DICTIONARY: Record<Language, Translations> = {
  ru: {
    nav: {
      live: 'Эфир',
      moderation: 'Модерация',
      settings: 'Настройки',
      wizard: 'Мастер настройки',
      exitDemo: 'Выйти из демо',
    },
    titlebar: {
      statusTooltip: 'Состояние сервисов (Twitch, Spotify, Награда, Плеер)',
      servicesTitle: 'Готовность сервисов',
      servicesSubtitle: 'Twitch · Spotify · Награда · Плеер',
      checkPlayer: 'Проверить плеер',
      openWizard: 'Мастер настройки',
      allReady: '4 / 4 готовы',
      needsAttention: 'Требует внимания',
      minimize: 'Свернуть',
      maximize: 'Развернуть',
      close: 'Закрыть',
    },
    services: {
      twitch: 'Twitch',
      spotify: 'Spotify',
      reward: 'Награда',
      player: 'Плеер',
      states: {
        Unchecked: { label: 'Не проверено', hint: 'Запустите проверку в Мастере настройки' },
        Ready: { label: 'Готово', hint: 'Подключено и готово к эфиру' },
        Reconnect: { label: 'Переподключить', hint: 'Сессия истекла или аккаунт не подключён' },
        AccessDenied: { label: 'Нет доступа', hint: 'Проверьте права приложения или Spotify Premium' },
        Retry: { label: 'Повторить', hint: 'Временная сетевая ошибка — попробуйте ещё раз' },
        Storage: { label: 'Хранилище', hint: 'Ошибка чтения защищённого профиля настроек' },
        MissingPermissions: { label: 'Нет прав', hint: 'Переподключите Twitch с правами на награды и чат' },
        RewardUnavailable: { label: 'Недоступна', hint: 'Выберите существующую или создайте новую награду' },
        RewardSettings: { label: 'Настройка', hint: 'Включите награду и обязательный ввод текста от зрителя' },
        NoActivePlayer: { label: 'Нет плеера', hint: 'Откройте Spotify и включите любой трек на пару секунд' },
        RestrictedPlayer: { label: 'Ограничено', hint: 'Текущее устройство Spotify запрещает удалённое управление' },
      },
    },
    live: {
      nowPlaying: 'Сейчас играет',
      idleTitle: 'Spotify плеер не воспроизводит трек',
      idleSubtitle: 'Включите музыку в Spotify на ПК — обложка и прогресс появятся автоматически',
      requestedBy: 'Заказал',
      noDevice: 'Устройство не активно',
      liveOnAir: 'В эфире',
      connecting: 'Подключение…',
      stopped: 'Стоп',
      start: 'Запустить',
      stop: 'Остановить',
      demo: 'Демо',
      demoBanner: 'Демо-режим: проверьте добавление в очередь, выбор трека и возврат баллов.',
      demoSuccess: 'Успешный заказ',
      demoRefund: 'Возврат баллов',
      demoChoose: 'Ручной выбор трека',
      exitDemo: 'Выйти из демо',
      skip: 'Пропустить',
      resetVotes: 'Сброс',
      votingDisabled: 'Голосование !skip выключено',
      firstVoteSets: 'Первый !skip задаст порог',
      viewers: 'зрителей',
      upNext: 'Следом',
      history: 'История',
      emptyHistory: 'Здесь появятся сыгранные и отклонённые заказы.',
      openRequests: 'Открыть заказы',
      closeRequests: 'Закрыть заказы',
      keepClosed: 'Оставить закрытыми',
      intakeLimit: 'Пауза по лимиту',
      intakeManual: 'Закрыто вручную',
      intakeDisabled: 'Награда отключена в Twitch',
      intakeUnknown: 'Проверить награду',
      timeEstimate: 'Примерное время до конца заказов, включая остаток текущего заказа',
      searchPlaceholder: 'Поиск: зритель, трек, артист',
      filterAll: 'Все статусы',
      selectAll: 'Выбрать все',
      clearSelection: 'Снять выбор',
      hideSelected: 'Скрыть выбранные',
      clearPlayed: 'Очистить сыгранные',
      markPlayed: 'Отметить сыгранным',
      emptyQueue: 'В очереди пока нет треков.',
      emptyFilter: 'По текущему фильтру заказов не найдено.',
      manualLinkToggle: 'Ссылка вручную',
      manualLinkPlaceholder: 'Вставьте ссылку Spotify (open.spotify.com/track/… или spotify:track:…)',
      manualSubmit: 'Поставить',
      manualSample: 'Тестовая ссылка',
      pickTitle: 'Выберите версию в Spotify',
      rememberChoiceHint: 'Запомним выбор для этого видео',
      autoRefund: 'Автовозврат',
      timerOff: 'Таймер выкл.',
      timerExpired: 'Время истекло',
      sourceLink: 'Исходная ссылка',
      pickBtn: 'Поставить',
      refundBtn: 'Вернуть баллы',
      alreadyAddedBtn: 'Уже добавлен',
      wrongChannel: 'Заказ относится к другому каналу Twitch — подтверждение недоступно.',
      explicitTag: 'E',
      noCandidates: 'Автосовпадения не найдены — вставьте ссылку на трек Spotify вручную или верните баллы.',
    },
    orderStatus: {
      pending: 'В обработке',
      sending: 'Отправка',
      queued: 'Подтверждение',
      done: 'В очереди',
      played: 'Сыгран',
      reject: 'Возврат…',
      canceled: 'Возвращён',
      needs_track: 'Выбор трека',
      uncertain: 'На проверке',
      manual: 'На проверке',
    },
    moderation: {
      title: 'Модерация и защита очереди',
      subtitle: 'Фильтры срабатывают до отправки в Spotify. Отклонённые заказы возвращают баллы зрителю автоматически.',
      lockMsg: 'Приём заказов активен. Остановите эфир, чтобы изменять правила модерации.',
      stopToEdit: 'Остановить приём',
      unsavedMsg: 'Есть несохранённые изменения правил модерации.',
      save: 'Сохранить правила',
      discard: 'Отменить',
      coreCard: 'Основные ограничения и лимиты',
      lockedBadge: 'Заблокировано',
      editableBadge: 'Доступно',
      listsCard: 'Чёрные списки треков и исполнителей',
      blockDuplicates: 'Блокировать дубликаты',
      blockDuplicatesHint: 'Отклонять трек, если он уже играет или стоит в активной очереди (URI и название/артист).',
      blockExplicit: 'Блокировать Explicit (18+)',
      blockExplicitHint: 'Не пропускать треки с пометкой ненормативной лексики Spotify.',
      maxTrackMinutes: 'Макс. длительность трека',
      maxTrackMinutesHint: '0 — без ограничения по длительности (до 1440 мин).',
      queueLimit: 'Мягкий лимит очереди',
      queueLimitOffHint: 'Выключен. Задайте лимит, чтобы приём закрывался и открывался автоматически.',
      queueLimitReopenHint: 'Приём возобновится на {minutes} мин. Введите 0 для отключения.',
      viewerQuota: 'Лимит на одного зрителя',
      viewerQuotaHint: 'Максимум заказов за окно (до 3 активных одновременно).',
      tracksUnit: 'треков за',
      minutesUnit: 'мин',
      blockedTracks: 'Запрещённые треки и слова',
      blockedTracksHint: 'По одной записи на строку: название, ключевое слово или ссылка/URI Spotify.',
      blockedTracksPlaceholder: 'Например:\nspotify:track:...\n10 hours\nearrape',
      blockedArtists: 'Запрещённые исполнители',
      blockedArtistsHint: 'По одному имени исполнителя на строку.',
      blockedArtistsPlaceholder: 'Например:\nArtist Name',
      savedToast: 'Правила модерации сохранены',
    },
    settings: {
      title: 'Настройки TrackBridge',
      subtitle: 'Подключения, награда баллов канала, чат, голосование !skip, звук и диагностика.',
      lockMsg: 'Приём заказов активен: подключения, режим !skip и импорт звука заблокированы.',
      stopToEdit: 'Остановить приём',
      connectionsCard: 'Подключения и награда Twitch',
      chatVotingCard: 'Чат Twitch, очередь и !skip',
      soundCard: 'Звук нового заказа',
      twitchId: 'Twitch Client ID',
      spotifyId: 'Spotify Client ID',
      connect: 'Подключить',
      cancelConnect: 'Отмена',
      connected: 'Подключён',
      notConnected: 'Не подключён',
      saveIds: 'Сохранить ID',
      redirectUri: 'Redirect URI',
      copy: 'Копировать',
      devPortalTwitch: 'Twitch Dev',
      devPortalSpotify: 'Spotify Dev',
      premiumNote: 'Для управления очередью нужен Spotify Premium.',
      rewardLabel: 'Награда баллов канала',
      noRewardSelected: '— Награда не выбрана —',
      refreshRewards: 'Обновить',
      createRewardPlaceholder: 'Заказать трек',
      createRewardCost: 'Баллы',
      createRewardBtn: 'Создать',
      notifyQueued: 'Анонс в чат Twitch',
      notifyQueuedHint: 'Писать в чат «@user Добавлено в очередь: Артист — Трек».',
      autoHidePlayed: 'Скрывать сыгранные',
      autoHidePlayedHint: 'Убирать прослушанные заказы из списка автоматически.',
      trackChoiceMinutes: 'Автовозврат (мин)',
      trackChoiceHint: '0 — отключить таймер выбора трека.',
      apply: 'Применить',
      votingEnabled: 'Голосование !skip в чате',
      votingEnabledHint: 'Разрешить зрителям голосовать за пропуск трека.',
      skipAutomatic: 'Автопорог по зрителям',
      skipAutomaticHint: 'Считать порог от онлайна (выкл. = фиксированное число).',
      skipManualVotes: 'Порог голосов (!skip)',
      votesUnit: 'голосов',
      soundEnabled: 'Звуковое уведомление',
      soundEnabledHint: 'Сигнал при новом заказе или необходимости выбора трека.',
      soundVolume: 'Громкость',
      previewSound: 'Тест',
      importSound: 'Выбрать аудио…',
      defaultSound: 'Стандартный',
      builtinSoundActive: 'Встроенный сигнал',
      devTitle: 'Диагностика и разработчикам',
      licenseLink: 'Лицензия GNU GPL 3.0 (GPL-3.0-only)',
      checkUpdates: 'Проверить обновления',
      checkingUpdates: 'Проверка…',
      installUpdate: 'Установить обновление',
      minimizeTray: 'Свернуть в трей',
      openJournal: 'Открыть журнал',
      repoLink: 'GitHub',
      guideLink: 'Инструкция',
      firstRunSteps: [
        'На Windows запустите установщик или распакуйте ZIP целиком и откройте TrackBridge.exe.',
        'В мастере настройки укажите Twitch Client ID и подключите канал. Добавьте Redirect URI из мастера в настройки приложения Spotify, затем введите Spotify Client ID и подключите аккаунт с Premium.',
        'Выберите награду за баллы канала с полем для текста. Включите трек в Spotify на компьютере и проверьте плеер в мастере.',
        'На вкладке «Эфир» нажмите «Запустить». Активируйте награду в Twitch со ссылкой на трек Spotify и проверьте, что заказ появился в очереди.',
      ],
    },
    wizard: {
      title: 'Мастер настройки',
      subtitle: 'Четыре шага до запуска приёма заказов на втором мониторе.',
      installHint: 'Windows: запустите установщик или распакуйте ZIP целиком и откройте TrackBridge.exe. Пройдите шаги ниже и нажмите «Запустить» на вкладке «Эфир».',
      installGuide: 'Установка и первый запуск',
      setupNext: 'Сохранить ID и далее',
      steps: {
        twitch: {
          title: 'Twitch',
          desc: 'Авторизация канала',
          body: 'Укажите Twitch Client ID из Twitch Developer Console и подключите аккаунт канала. Код Device Flow скрыт маской для безопасности на стриме.',
        },
        spotify: {
          title: 'Spotify',
          desc: 'PKCE (нужен Premium)',
          body: 'Укажите Spotify Client ID и добавьте локальный Redirect URI ниже в Spotify Developer Dashboard. Токены шифруются Windows DPAPI.',
        },
        reward: {
          title: 'Награда',
          desc: 'Баллы канала Twitch',
          body: 'Выберите существующую награду с полем ввода текста зрителя или создайте готовую награду TrackBridge в один клик.',
        },
        player: {
          title: 'Плеер',
          desc: 'Активное устройство',
          body: 'Откройте Spotify на ПК и запустите любой трек на пару секунд, чтобы TrackBridge увидел активное устройство воспроизведения.',
        },
      },
      checkReward: 'Проверить награду',
      checkPlayerAndSetup: 'Проверить плеер и настройки',
      jumpToAttention: 'Перейти к проблемному шагу',
      back: 'Назад',
      next: 'Далее',
      finish: 'Готово · в эфир',
      firstRequest: {
        title: 'Первый заказ',
        idlePrompt: 'Можно проследить за реальным заказом Twitch или сразу перейти в эфир.',
        sendPrompt: 'Отправьте ссылку Spotify или YouTube через награду Twitch «{reward}».',
        watchNext: 'Отследить следующий заказ',
        startTaking: 'Запустить приём заказов',
        stages: {
          received: 'Ссылка получена',
          matched: 'Трек найден',
          queued: 'В очереди Spotify',
          confirmed: 'Twitch подтвердил',
        },
      },
    },
    modals: {
      journalTitle: 'Журнал событий',
      journalSubtitle: 'Оперативный лог EventSub, Spotify API и модерации',
      autoScroll: 'Автопрокрутка',
      copy: 'Копировать',
      clear: 'Очистить',
      close: 'Закрыть',
      journalEmpty: 'Журнал пуст. Новые события появятся здесь автоматически.',
      deviceTitle: 'Вход в Twitch (Device Flow)',
      deviceSubtitle: 'Введите код подтверждения в открывшемся окне браузера. Код скрыт маской для безопасности на стриме.',
      deviceShowCode: 'Показать код',
      deviceHideCode: 'Скрыть код',
      deviceCopyCode: 'Копировать код',
      deviceExpiresIn: 'Действует ещё',
      deviceCancel: 'Отменить вход',
      confirmCancel: 'Отмена',
      confirmRefundTitle: 'Вернуть баллы зрителю?',
      confirmRefundBody: 'Заказ будет отменён, а баллы канала Twitch вернутся зрителю.',
      confirmRefundAction: 'Вернуть баллы',
      confirmAddedTitle: 'Отметить заказ как добавленный?',
      confirmAddedBody: 'Подтвердите только если трек уже точно находится в очереди Spotify — баллы зрителя будут списаны.',
      confirmAddedAction: 'Подтвердить (уже добавлен)',
      confirmUpdateTitle: 'Установить обновление TrackBridge?',
      confirmUpdateBody: 'Приложение закроется, применит подписанное обновление и перезапустится автоматически.',
      confirmUpdateAction: 'Установить и перезапустить',
      discardSlidersTitle: 'Закрыть без сохранения?',
      discardSlidersAction: 'Выйти без сохранения',
      unsavedSliders: 'Не удалось сохранить значения ползунков. Повторите сохранение в настройках.',
    },
    toasts: {
      copied: 'Скопировано в буфер обмена',
      copyFailed: 'Не удалось скопировать в буфер обмена',
      idsSaved: 'Client ID сохранены',
      timeoutSaved: 'Таймер автовозврата обновлён',
      soundImported: 'Звук уведомления обновлён',
      soundReset: 'Возвращён стандартный сигнал',
      updateUpToDate: 'Установлена актуальная версия TrackBridge',
      updateReady: 'Доступно подписанное обновление TrackBridge',
      logsCopied: 'Журнал событий скопирован',
    },
  },
  en: {
    nav: {
      live: 'Live Desk',
      moderation: 'Moderation',
      settings: 'Settings',
      wizard: 'Setup Wizard',
      exitDemo: 'Exit Demo',
    },
    titlebar: {
      statusTooltip: 'Service readiness (Twitch, Spotify, Reward, Player)',
      servicesTitle: 'Service Readiness',
      servicesSubtitle: 'Twitch · Spotify · Reward · Player',
      checkPlayer: 'Check player',
      openWizard: 'Setup wizard',
      allReady: '4 / 4 ready',
      needsAttention: 'Needs attention',
      minimize: 'Minimize',
      maximize: 'Maximize',
      close: 'Close',
    },
    services: {
      twitch: 'Twitch',
      spotify: 'Spotify',
      reward: 'Reward',
      player: 'Player',
      states: {
        Unchecked: { label: 'Unchecked', hint: 'Run verification in Setup Wizard' },
        Ready: { label: 'Ready', hint: 'Connected and ready to go live' },
        Reconnect: { label: 'Reconnect', hint: 'Session expired or account not connected' },
        AccessDenied: { label: 'Access denied', hint: 'Check app permissions or Spotify Premium' },
        Retry: { label: 'Retry', hint: 'Temporary network issue — please retry' },
        Storage: { label: 'Storage', hint: 'Failed to read encrypted local profile' },
        MissingPermissions: { label: 'Permissions', hint: 'Reconnect Twitch with rewards and chat scopes' },
        RewardUnavailable: { label: 'Unavailable', hint: 'Select an existing reward or create a new one' },
        RewardSettings: { label: 'Reward config', hint: 'Enable reward and require viewer text input' },
        NoActivePlayer: { label: 'No player', hint: 'Open Spotify desktop and play any track briefly' },
        RestrictedPlayer: { label: 'Restricted', hint: 'Current Spotify device restricts remote queue' },
      },
    },
    live: {
      nowPlaying: 'Now Playing',
      idleTitle: 'Spotify player is idle',
      idleSubtitle: 'Start playback in Spotify desktop — cover art and progress appear automatically',
      requestedBy: 'Requested by',
      noDevice: 'No active device',
      liveOnAir: 'On Air',
      connecting: 'Connecting…',
      stopped: 'Stopped',
      start: 'Start',
      stop: 'Stop',
      demo: 'Demo',
      demoBanner: 'Demo mode: try adding a request to the queue, choosing a track, and refunding points.',
      demoSuccess: 'Successful request',
      demoRefund: 'Points refund',
      demoChoose: 'Manual track selection',
      exitDemo: 'Exit demo',
      skip: 'Skip',
      resetVotes: 'Reset',
      votingDisabled: '!skip voting is disabled',
      firstVoteSets: 'First !skip sets threshold',
      viewers: 'viewers',
      upNext: 'Up next',
      history: 'History',
      emptyHistory: 'Played and rejected requests will appear here.',
      openRequests: 'Open requests',
      closeRequests: 'Close requests',
      keepClosed: 'Keep closed',
      intakeLimit: 'Queue limit reached',
      intakeManual: 'Closed manually',
      intakeDisabled: 'Reward disabled on Twitch',
      intakeUnknown: 'Check reward',
      timeEstimate: 'Estimated request time left, including the current request',
      searchPlaceholder: 'Search viewer, track, or artist',
      filterAll: 'All statuses',
      selectAll: 'Select all',
      clearSelection: 'Clear selection',
      hideSelected: 'Hide selected',
      clearPlayed: 'Clear played',
      markPlayed: 'Mark as played',
      emptyQueue: 'No tracks waiting.',
      emptyFilter: 'No requests match the current filter.',
      manualLinkToggle: 'Manual link',
      manualLinkPlaceholder: 'Paste Spotify track URL (open.spotify.com/track/… or spotify:track:…)',
      manualSubmit: 'Queue',
      manualSample: 'Sample link',
      pickTitle: 'Pick the Spotify match',
      rememberChoiceHint: 'Your choice will be saved for this video',
      autoRefund: 'Auto-refund',
      timerOff: 'Timer off',
      timerExpired: 'Expired',
      sourceLink: 'Source link',
      pickBtn: 'Queue',
      refundBtn: 'Refund points',
      alreadyAddedBtn: 'Already added',
      wrongChannel: 'This request belongs to a different Twitch channel and cannot be confirmed here.',
      explicitTag: 'E',
      noCandidates: 'No automatic matches found — paste a Spotify link manually or refund points.',
    },
    orderStatus: {
      pending: 'Pending',
      sending: 'Sending',
      queued: 'Confirming',
      done: 'In queue',
      played: 'Played',
      reject: 'Refunding…',
      canceled: 'Refunded',
      needs_track: 'Track choice',
      uncertain: 'Needs review',
      manual: 'Needs review',
    },
    moderation: {
      title: 'Moderation & Queue Protection',
      subtitle: 'Rules run before queueing in Spotify. Rejected requests refund Twitch points automatically.',
      lockMsg: 'Request reception is active. Stop intake to edit moderation rules.',
      stopToEdit: 'Stop intake',
      unsavedMsg: 'You have unsaved moderation rule changes.',
      save: 'Save rules',
      discard: 'Discard',
      coreCard: 'Core Limits & Protections',
      lockedBadge: 'Locked',
      editableBadge: 'Editable',
      listsCard: 'Blocked Tracks & Artists',
      blockDuplicates: 'Block duplicate tracks',
      blockDuplicatesHint: 'Reject songs already playing or queued (checked by URI and title/artist).',
      blockExplicit: 'Block Explicit tracks',
      blockExplicitHint: 'Automatically reject Spotify tracks marked as explicit.',
      maxTrackMinutes: 'Max track length',
      maxTrackMinutesHint: '0 = unlimited duration (up to 1440 min).',
      queueLimit: 'Soft queue duration limit',
      queueLimitOffHint: 'Off. Set a limit to pause and resume requests automatically.',
      queueLimitReopenHint: 'Requests reopen at {minutes} min. Set 0 to disable.',
      viewerQuota: 'Per-viewer quota',
      viewerQuotaHint: 'Max tracks per window (up to 3 active at once).',
      tracksUnit: 'tracks per',
      minutesUnit: 'min',
      blockedTracks: 'Blocked tracks & keywords',
      blockedTracksHint: 'One entry per line: title, keyword, or Spotify URL/URI.',
      blockedTracksPlaceholder: 'Example:\nspotify:track:...\n10 hours\nearrape',
      blockedArtists: 'Blocked artists',
      blockedArtistsHint: 'One artist name per line.',
      blockedArtistsPlaceholder: 'Example:\nArtist Name',
      savedToast: 'Moderation rules saved',
    },
    settings: {
      title: 'TrackBridge Settings',
      subtitle: 'Connections, Twitch reward, chat replies, !skip voting, sound alerts, and diagnostics.',
      lockMsg: 'Intake is live: connections, !skip mode, and audio import are locked while running.',
      stopToEdit: 'Stop intake',
      connectionsCard: 'Connections & Channel Reward',
      chatVotingCard: 'Twitch Chat, Queue & !skip',
      soundCard: 'Notification Sound',
      twitchId: 'Twitch Client ID',
      spotifyId: 'Spotify Client ID',
      connect: 'Connect',
      cancelConnect: 'Cancel',
      connected: 'Connected',
      notConnected: 'Not connected',
      saveIds: 'Save IDs',
      redirectUri: 'Redirect URI',
      copy: 'Copy',
      devPortalTwitch: 'Twitch Dev',
      devPortalSpotify: 'Spotify Dev',
      premiumNote: 'Spotify Premium is required to control the queue.',
      rewardLabel: 'Channel Points Reward',
      noRewardSelected: '— No reward selected —',
      refreshRewards: 'Refresh',
      createRewardPlaceholder: 'Song Request',
      createRewardCost: 'Cost',
      createRewardBtn: 'Create',
      notifyQueued: 'Announce in Twitch chat',
      notifyQueuedHint: 'Post "@user Added to queue: Artist — Title" on fulfillment.',
      autoHidePlayed: 'Auto-hide played tracks',
      autoHidePlayedHint: 'Automatically clear finished tracks from the active list.',
      trackChoiceMinutes: 'Auto-refund (min)',
      trackChoiceHint: '0 disables the track selection auto-refund timer.',
      apply: 'Apply',
      votingEnabled: 'Enable !skip in chat',
      votingEnabledHint: 'Allow viewers to vote to skip the current track.',
      skipAutomatic: 'Auto viewer threshold',
      skipAutomaticHint: 'Scale skip votes with live viewer count (off = manual number).',
      skipManualVotes: 'Skip vote threshold',
      votesUnit: 'votes',
      soundEnabled: 'Play alert sound',
      soundEnabledHint: 'Short audio cue on incoming requests or manual reviews.',
      soundVolume: 'Volume',
      previewSound: 'Preview',
      importSound: 'Import audio…',
      defaultSound: 'Default',
      builtinSoundActive: 'Built-in chime',
      devTitle: 'Diagnostics & Developers',
      licenseLink: 'GNU GPL 3.0 license (GPL-3.0-only)',
      checkUpdates: 'Check updates',
      checkingUpdates: 'Checking…',
      installUpdate: 'Install update',
      minimizeTray: 'Minimize to tray',
      openJournal: 'Open event log',
      repoLink: 'GitHub',
      guideLink: 'Setup guide',
      firstRunSteps: [
        'On Windows, run the installer or extract the entire ZIP and open TrackBridge.exe.',
        'In the Setup Wizard, enter your Twitch Client ID and connect your channel. Add the wizard’s Redirect URI to your Spotify app settings, then enter your Spotify Client ID and connect your Premium account.',
        'Select a Channel Points reward that requires text input. Play a track in Spotify on your PC and check the player in the wizard.',
        'On the Live tab, choose Start. Redeem the Twitch reward with a Spotify track link and check that the request appears in the queue.',
      ],
    },
    wizard: {
      title: 'Setup Wizard',
      subtitle: 'Four quick checks before going live on your second monitor.',
      installHint: 'On Windows, run the installer or extract the entire ZIP and open TrackBridge.exe. Complete the steps below and choose Start on the Live tab.',
      installGuide: 'Installation and first run',
      setupNext: 'Save ID and continue',
      steps: {
        twitch: {
          title: 'Twitch',
          desc: 'Broadcaster login',
          body: 'Enter your Twitch Client ID from Twitch Developer Console and connect your broadcaster account. Device Flow codes stay masked for stream safety.',
        },
        spotify: {
          title: 'Spotify',
          desc: 'PKCE (Premium req.)',
          body: 'Enter your Spotify Client ID and add the local Redirect URI below in Spotify Developer Dashboard. Tokens are encrypted locally via Windows DPAPI.',
        },
        reward: {
          title: 'Reward',
          desc: 'Channel Points',
          body: 'Pick an existing Channel Points reward with viewer text input enabled, or create a ready-to-use TrackBridge reward in one click.',
        },
        player: {
          title: 'Player',
          desc: 'Active desktop device',
          body: 'Open Spotify on your PC and play any track briefly so TrackBridge detects an active playback device.',
        },
      },
      checkReward: 'Check reward',
      checkPlayerAndSetup: 'Check player & setup',
      jumpToAttention: 'Jump to step needing attention',
      back: 'Back',
      next: 'Next',
      finish: 'Finish & go live',
      firstRequest: {
        title: 'First request',
        idlePrompt: 'Follow a real Twitch request here or skip to Live.',
        sendPrompt: 'Send a Spotify or YouTube link using the Twitch reward “{reward}”.',
        watchNext: 'Watch next request',
        startTaking: 'Start taking requests',
        stages: {
          received: 'Link received',
          matched: 'Spotify match',
          queued: 'Queued',
          confirmed: 'Twitch confirmed',
        },
      },
    },
    modals: {
      journalTitle: 'Event Log',
      journalSubtitle: 'Live EventSub, Spotify API, and moderation diagnostics',
      autoScroll: 'Auto-scroll',
      copy: 'Copy',
      clear: 'Clear',
      close: 'Close',
      journalEmpty: 'Log is empty. New events will appear here automatically.',
      deviceTitle: 'Twitch Sign-In (Device Flow)',
      deviceSubtitle: 'Enter the verification code in your browser window. The code is masked by default for stream safety.',
      deviceShowCode: 'Show code',
      deviceHideCode: 'Hide code',
      deviceCopyCode: 'Copy code',
      deviceExpiresIn: 'Expires in',
      deviceCancel: 'Cancel sign-in',
      confirmCancel: 'Cancel',
      confirmRefundTitle: 'Refund viewer points?',
      confirmRefundBody: 'This request will be cancelled and Twitch Channel Points will be refunded to the viewer.',
      confirmRefundAction: 'Refund points',
      confirmAddedTitle: 'Mark as already added?',
      confirmAddedBody: 'Confirm only if the track is already in your Spotify queue — viewer points will be redeemed.',
      confirmAddedAction: 'Confirm (already added)',
      confirmUpdateTitle: 'Install TrackBridge update?',
      confirmUpdateBody: 'The app will close, apply the signed update, and relaunch automatically.',
      confirmUpdateAction: 'Install & restart',
      discardSlidersTitle: 'Close without saving?',
      discardSlidersAction: 'Exit without saving',
      unsavedSliders: 'Slider values could not be saved. You can retry in Settings.',
    },
    toasts: {
      copied: 'Copied to clipboard',
      copyFailed: 'Could not copy to clipboard',
      idsSaved: 'Client IDs saved',
      timeoutSaved: 'Auto-refund timer updated',
      soundImported: 'Notification sound updated',
      soundReset: 'Restored default chime',
      updateUpToDate: 'TrackBridge is up to date',
      updateReady: 'A signed TrackBridge update is ready',
      logsCopied: 'Event log copied to clipboard',
    },
  },
};

export function getTranslations(lang: string | undefined): Translations {
  return lang === 'en' ? DICTIONARY.en : DICTIONARY.ru;
}
