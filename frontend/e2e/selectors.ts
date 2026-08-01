// frontend/e2e/selectors.ts
// 全部 data-testid 集中管理（spec §12.3 命名规范：{view}_{element}_{state}）
// 来源：真实运行应用 DOM 全量探测（99-probe，2026-08-01，task-11-migration-part2-report 记录）。
// 原则：只保留真实存在的 testid；旧 spec 假设但产品端不存在的 key 已删除并记录在产品差距清单。
export const SEL = {
  // 通用 / 标题栏 / 状态栏（全视图）
  titlebar: '[data-testid="titlebar"]',
  appTitle: '[data-testid="app-title"]',
  appIcon: '[data-testid="app-icon"]',
  modeSwitch: '[data-testid="mode-switch"]',
  switchLibrary: '[data-testid="switch-library"]',
  switchDevelop: '[data-testid="switch-develop"]',
  switchBatch: '[data-testid="switch-batch"]',
  backendIndicator: '[data-testid="backend-indicator"]',
  backendDot: '[data-testid="backend-dot"]',
  backendLabel: '[data-testid="backend-label"]',
  settingsButton: '[data-testid="settings-button"]',
  statusBar: '[data-testid="status-bar"]',
  statusLeft: '[data-testid="status-left"]',
  backendStatus: '[data-testid="backend-status"]',
  statusMode: '[data-testid="status-mode"]',
  pipelineStatus: '[data-testid="pipeline-status"]',
  fileCount: '[data-testid="file-count"]',
  selectionCount: '[data-testid="selection-count"]',

  // Library 视图
  libraryView: '[data-testid="library-view"]',
  filmstripPanel: '[data-testid="filmstrip-panel"]',
  filmstripToolbar: '[data-testid="filmstrip-toolbar"]',
  toolbarImport: '[data-testid="toolbar-import"]',
  toolbarClear: '[data-testid="toolbar-clear"]',
  filterBar: '[data-testid="filter-bar"]',
  filterSearch: '[data-testid="filter-search"]',
  filterTypeSelect: '[data-testid="filter-type-select"]',
  sortBar: '[data-testid="sort-bar"]',
  groupChips: '[data-testid="group-chips"]',
  groupAdd: '[data-testid="group-add"]',
  multiSelectBar: '[data-testid="multi-select-bar"]',
  multiSelectGroup: '[data-testid="multi-select-group"]',
  sendToBatch: '[data-testid="send-to-batch"]',
  filmstripList: '[data-testid="filmstrip-list"]',
  filmstripListEmpty: '[data-testid="filmstrip-list-empty"]',
  filmstripLoading: '[data-testid="filmstrip-loading"]',
  filmstripError: '[data-testid="filmstrip-error"]',
  filmstripRetry: '[data-testid="filmstrip-retry"]',
  imageCard: '[data-testid="image-card"]',
  galleryGrid: '[data-testid="gallery-grid"]',
  galleryCard: '[data-testid="gallery-card"]',
  infoPanel: '[data-testid="info-panel"]',
  resizablePanel: '[data-testid="resizable-panel"]',
  splitter: '[data-testid="splitter"]',

  // Develop 视图
  developView: '[data-testid="develop-view"]',
  dagEditor: '[data-testid="dag-editor"]',
  dagNode: '[data-testid="dag-node"]',
  dagReactFlow: '[data-testid="dag-editor"] .react-flow',
  reactFlowEdge: '.react-flow__edge',
  pipelineToolbar: '[data-testid="pipeline-toolbar"]',
  undoButton: '[data-testid="undo-button"]',
  redoButton: '[data-testid="redo-button"]',
  pluginBrowser: '[data-testid="plugin-browser"]',
  pluginSearch: '[data-testid="plugin-search"]',
  pluginCard: '[data-testid="plugin-card"]',
  parameterPanel: '[data-testid="parameter-panel"]',
  paramsEmpty: '[data-testid="params-empty"]',
  contextBar: '[data-testid="context-bar"]',
  overrideToggle: '[data-testid="override-toggle"]',
  pluginHeader: '[data-testid="plugin-header"]',
  paramRow: '[data-testid="param-row"]',
  paramSection: '[data-testid="param-section"]',
  overrideDot: '[data-testid="override-dot"]',
  previewCanvas: '[data-testid="preview-canvas"]',
  previewEmpty: '[data-testid="preview-empty"]',
  previewImg: '[data-testid="preview-img"]',
  previewLoading: '[data-testid="preview-loading"]',
  previewError: '[data-testid="preview-error"]',
  zoomIn: '[data-testid="zoom-in"]',
  zoomOut: '[data-testid="zoom-out"]',
  zoomFit: '[data-testid="zoom-fit"]',
  beforeAfterToggle: '[data-testid="before-after-toggle"]',

  // Batch 视图
  batchView: '[data-testid="batch-view"]',
  batchQueue: '[data-testid="batch-queue"]',
  batchQueueEmpty: '[data-testid="batch-queue-empty"]',
  batchQueueRow: '[data-testid="batch-queue-row"]',
  batchQueueLoading: '[data-testid="batch-queue-loading"]',
  batchQueueError: '[data-testid="batch-queue-error"]',
  batchProgress: '[data-testid="batch-progress"]',
  batchStatCompleted: '[data-testid="batch-stat-completed"]',
  batchStatProcessing: '[data-testid="batch-stat-processing"]',
  batchStatFailed: '[data-testid="batch-stat-failed"]',
  batchStatPending: '[data-testid="batch-stat-pending"]',
  batchParams: '[data-testid="batch-params"]',
  batchStart: '[data-testid="batch-start"]',
  batchStop: '[data-testid="batch-stop"]',
  batchPause: '[data-testid="batch-pause"]',
  batchResume: '[data-testid="batch-resume"]',
  applyToAll: '[data-testid="apply-to-all"]',
  batchLog: '[data-testid="batch-log"]',
  stageProgress: '[data-testid="stage-progress"]',

  // 日志（LogView 挂载于 batch-log 内）
  logView: '[data-testid="log-view"]',
  logEntry: '[data-testid="log-entry"]',
  logLevelFilter: '[data-testid="log-level-filter"]',
  logSourceFilter: '[data-testid="log-source-filter"]',

  // 设置对话框
  settingsDialog: '[data-testid="settings-dialog"]',
  settingsTabs: '[data-testid="settings-tabs"]',
  settingsTabGeneral: '[data-testid="settings-tab-general"]',
  settingsTabBackend: '[data-testid="settings-tab-backend"]',
  settingsTabOutput: '[data-testid="settings-tab-output"]',
  settingsTabAdvanced: '[data-testid="settings-tab-advanced"]',

  // Toast
  toastContainer: '[data-testid="toast-container"]',
  toastItem: '[data-testid="toast-item"]',

  // 通用探测（00-smoke 清单 dump）
  dataTestidAttr: '[data-testid]',
} as const;

/** 参数行内输入框（SliderWidget 的 range / NumberWidget 的 number） */
export const paramRowInput = (kind: 'range' | 'number'): string =>
  `${SEL.paramRow} input[type="${kind}"]`;

/** 参数行内的开关（BoolWidget 的 checkbox） */
export const paramRowBoolInput = `${SEL.paramRow} input[type="checkbox"]`;

/**
 * 按显示名定位插件卡片（真实 DOM 无 per-plugin testid / data-op-id；
 * 卡片以 display_name 文本区分，如 "Exposure" / "Tone Curve"）。
 */
export const pluginCardByName = (displayName: string): string => SEL.pluginCard;
