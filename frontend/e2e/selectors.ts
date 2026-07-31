// frontend/e2e/selectors.ts
// 全部 data-testid 集中管理（spec §12.3 命名规范：{view}_{element}_{state}）
// 来源：13 个现有 spec 实际引用的 ~80 个 testid（T7b 迁移时核对补全）
// 说明：带 [UNVERIFIED] 标记的 key 在现有 spec / 前端 DOM 中未出现，
// 由 actions 原语按最佳猜测补充，T7b 迁移时核对真实 DOM 后调整。
export const SEL = {
  // 通用
  titlebar: '[data-testid="titlebar"]',
  appTitle: '[data-testid="app-title"]',
  statusBar: '[data-testid="status-bar"]',
  statusMode: '[data-testid="status-mode"]',
  fileCount: '[data-testid="file-count"]',
  backendIndicator: '[data-testid="backend-indicator"]',
  errorToast: '[data-testid="error-toast"]',
  // 模式切换
  switchLibrary: '[data-testid="switch-library"]',
  switchDevelop: '[data-testid="switch-develop"]',
  switchBatch: '[data-testid="switch-batch"]',
  // Library
  libraryView: '[data-testid="library-view"]',
  filmstrip: '[data-testid="filmstrip"]',
  filmstripPanel: '[data-testid="filmstrip-panel"]',
  filmstripEmpty: '[data-testid="filmstrip-empty"]',
  imageCard: '[data-testid="image-card"]',
  openFile: '[data-testid="open-file"]',
  fileInput: '[data-testid="file-input"]',
  sortBar: '[data-testid="sort-bar"]',
  filterSearch: '[data-testid="filter-search"]',
  groupChips: '[data-testid="group-chips"]',
  infoPanel: '[data-testid="info-panel"]',
  multiSelectBar: '[data-testid="multi-select-bar"]',
  // Develop
  developView: '[data-testid="develop-view"]',
  dagCanvas: '[data-testid="dag-canvas"]',
  dagEditor: '[data-testid="dag-editor"]',
  dagNode: '[data-testid="dag-node"]',
  dagEdge: '[data-testid="dag-edge"]',
  parameterPanel: '[data-testid="parameter-panel"]',
  parameterPanelEmpty: '[data-testid="parameter-panel-empty"]',
  pluginBrowser: '[data-testid="plugin-browser"]',
  pluginCard: '[data-testid="plugin-card"]',
  pluginSearch: '[data-testid="plugin-search"]',
  categoryFilter: '[data-testid="category-filter"]',
  previewView: '[data-testid="preview-view"]',
  previewImg: '[data-testid="preview-img"]',
  previewEmpty: '[data-testid="preview-empty"]',
  zoomIn: '[data-testid="zoom-in"]',
  zoomFit: '[data-testid="zoom-fit"]',
  zoomLevel: '[data-testid="zoom-level"]',
  beforeAfterToggle: '[data-testid="before-after-toggle"]',
  undoButton: '[data-testid="undo-button"]',
  redoButton: '[data-testid="redo-button"]',
  outputHandle: '[data-testid="output-handle"]',
  inputHandle: '[data-testid="input-handle"]',
  paramClampedIndicator: '[data-testid="param-clamped-indicator"]',
  paramSliderExposure: '[data-testid="param-slider-exposure"]',
  paramEnumWhiteBalance: '[data-testid="param-enum-white-balance"]',
  paramBoolEnabled: '[data-testid="param-bool-enabled"]',
  paramWidth: '[data-testid="param-width"]',
  paramHeight: '[data-testid="param-height"]',
  nodeEnableToggle: '[data-testid="node-enable-toggle"]',
  resetParams: '[data-testid="reset-params"]',
  // Batch
  batchView: '[data-testid="batch-view"]',
  batchQueue: '[data-testid="batch-queue"]',
  batchQueueEmpty: '[data-testid="batch-queue-empty"]',
  batchProgress: '[data-testid="batch-progress"]',
  batchParams: '[data-testid="batch-params"]',
  batchLog: '[data-testid="batch-log"]',
  batchStatus: '[data-testid="batch-status"]',
  batchError: '[data-testid="batch-error"]',
  startBatch: '[data-testid="start-batch"]',
  batchStart: '[data-testid="batch-start"]',
  batchDone: '[data-testid="batch-done"]',
  batchCompleted: '[data-testid="batch-completed"]',
  sendToBatch: '[data-testid="send-to-batch"]',
  selectAll: '[data-testid="select-all"]',
  outputPath: '[data-testid="output-path"]',
  applyToAll: '[data-testid="apply-to-all"]',
  // 日志
  logView: '[data-testid="log-view"]',
  logEntry: '[data-testid="log-entry"]',
  logLevelFilter: '[data-testid="log-level-filter"]',
  logSourceFilter: '[data-testid="log-source-filter"]',
  // 设置
  settingsButton: '[data-testid="settings-button"]',
  settingsDialog: '[data-testid="settings-dialog"]',
  settingsTabGeneral: '[data-testid="settings-tab-general"]',
  // 其他
  openFolder: '[data-testid="open-folder"]',
  openPluginBrowser: '[data-testid="open-plugin-browser"]',
  schemaError: '[data-testid="schema-error"]',
  retryButton: '[data-testid="retry-button"]',
  disconnectedWarning: '[data-testid="disconnected-warning"]',

  // ===== 以下为 spec 实扫增补（现有 13 spec 引用但不在上列）=====
  // Library / 状态
  backendStatus: '[data-testid="backend-status"]',
  contextBarImage: '[data-testid="context-bar-image"]',
  modeSwitch: '[data-testid="mode-switch"]',
  thumbnailSizeBtn: '[data-testid="thumbnail-size-btn"]',
  // Develop / 参数与插件
  paramRow: '[data-testid="param-row"]',
  pluginHeader: '[data-testid="plugin-header"]',
  pipelineError: '[data-testid="pipeline-error"]',
  overrideDotExposure: '[data-testid="override-dot-exposure"]',
  pluginCardExposure: '[data-testid="plugin-card-exposure"]',
  pluginCardCrop: '[data-testid="plugin-card-crop"]',
  pluginCardLevels: '[data-testid="plugin-card-levels"]',
  pluginCardToneCurve: '[data-testid="plugin-card-tone-curve"]',
  pluginCardWhiteBalance: '[data-testid="plugin-card-white-balance"]',
  pluginCardContrast: '[data-testid="plugin-card-contrast"]',
  // Batch
  batchLayout: '[data-testid="batch-layout"]',
  batchSummary: '[data-testid="batch-summary"]',
  progressBar: '[data-testid="progress-bar"]',
  logFilter: '[data-testid="log-filter"]',
  // 设置
  settingsTabAdvanced: '[data-testid="settings-tab-advanced"]',
  settingsTabBackend: '[data-testid="settings-tab-backend"]',
  settingsTabOutput: '[data-testid="settings-tab-output"]',

  // ===== 以下为 actions 原语按最佳猜测补充 [UNVERIFIED] =====
  // Batch 控制（T7b 核对真实 DOM）
  batchPause: '[data-testid="batch-pause"]',
  batchResume: '[data-testid="batch-resume"]',
  batchStop: '[data-testid="batch-stop"]',
  batchRetry: '[data-testid="batch-retry"]',
  queueItem: '[data-testid^="queue-item"]',
  // Pipeline 控制
  executePipeline: '[data-testid="execute-pipeline"]',
  duplicateNode: '[data-testid="duplicate-node"]',
  // Preset 保存/加载
  savePreset: '[data-testid="save-preset"]',
  presetNameInput: '[data-testid="preset-name-input"]',
  presetConfirm: '[data-testid="preset-confirm"]',
  loadPreset: '[data-testid="load-preset"]',
  presetItem: '[data-testid="preset-item"]',
  // Dialog
  openFileDialog: '[data-testid="open-file-dialog"]',

  // ===== T7b 迁移增补（现有 spec 引用的复合/形态选择器）=====
  // 02：多选态（image-card + .selected 类）
  imageCardSelected: '[data-testid="image-card"].selected',
  // 03：节点输出/输入口（React Flow 结构，first-child/last-child 定位）
  dagNodeFirstOutputHandle: '[data-testid="dag-node"]:first-child [data-testid="output-handle"]',
  dagNodeLastInputHandle: '[data-testid="dag-node"]:last-child [data-testid="input-handle"]',
} as const;

/** 按索引定位 image-card（spec 使用 image-card-0 / image-card-1） */
export const imageCardByIdx = (idx: number): string => `[data-testid="image-card-${idx}"]`;

/**
 * 按 opId 定位插件卡片。
 * 优先 data-op-id 属性（T7b 若前端未实现则回退到 per-plugin testid，
 * 如 plugin-card-exposure —— 现有 spec 的实际做法）。
 */
export const pluginCardById = (opId: string): string =>
  `[data-testid="plugin-card"][data-op-id="${opId}"], [data-testid="plugin-card-${opId}"]`;

/** 按第 n 个输出/输入口定位（08-errors 循环检测用例使用 :nth-child(n) 形态） */
export const handleByNth = (kind: 'output-handle' | 'input-handle', nth: number): string =>
  `[data-testid="${kind}"]:nth-child(${nth})`;
