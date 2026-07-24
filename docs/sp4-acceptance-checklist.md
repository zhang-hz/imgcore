# SP4 Frontend Acceptance Checklist

## Build and Structure
- [ ] Vite dev server starts (`npm run dev`)
- [ ] TypeScript compilation clean (`tsc --noEmit`)
- [ ] ESLint clean (`eslint src/`)
- [ ] Prettier clean (`prettier --check src/`)

## Components (verify each renders)

### Layout
- [ ] TitleBar with mode switch and settings button
- [ ] StatusBar with file count, mode, dirty state
- [ ] EditLayout: 3-column (filmstrip | preview | panel)
- [ ] BatchLayout: 2-column (queue+progress | log)

### Filmstrip
- [ ] FilmstripPanel with thumbnail grid
- [ ] ImageCard with selected state
- [ ] SortBar with mode select and direction toggle
- [ ] FilterBar with tag filters and search
- [ ] MultiSelectBar appears when items selected
- [ ] EmptyState when no files loaded

### Plugin Browser
- [ ] PluginBrowser with category listing
- [ ] PluginCard draggable to pipeline
- [ ] PluginSearch filters operators

### Preview
- [ ] PreviewView with zoom in/out/fit
- [ ] Zoom slider updates percentage
- [ ] Before/After toggle button
- [ ] Empty state when no image selected

### Pipeline Editor (React Flow)
- [ ] DAG canvas renders with grid background
- [ ] Drag-drop from PluginBrowser creates nodes
- [ ] DagNode shows operator name and params
- [ ] Edges connect nodes
- [ ] Node selection highlights in ParameterPanel
- [ ] Minimap visible
- [ ] Controls (zoom, fit) work
- [ ] Snap to grid enabled
- [ ] Delete key removes selected node

### Parameter Panel
- [ ] Empty state when no node selected
- [ ] PluginHeader with name and enable toggle
- [ ] ContextBar with plugin browser toggle
- [ ] ControlPanel renders schema-driven widgets
- [ ] ParamSection accordion groups
- [ ] ParamRow renders correct widget per type
- [ ] OverrideDot shown on overridden params
- [ ] Override mode toggle works

### Widgets
- [ ] SliderWidget with label and numeric input
- [ ] NumberWidget with min/max/step
- [ ] EnumWidget with options dropdown
- [ ] BoolWidget switch toggle
- [ ] TextWidget input field
- [ ] CurveWidget canvas with draggable points

### Batch Mode
- [ ] BatchControls with Run/Stop/Reset
- [ ] BatchQueue lists items with states
- [ ] BatchQueueRow shows queued/processing/done/failed
- [ ] BatchProgress bar with stats
- [ ] BatchLog with timestamped entries

### Settings
- [ ] SettingsDialog opens from TitleBar
- [ ] 4 tabs: General, Backend, Output, Advanced
- [ ] Settings persist across sessions

## Integration
- [ ] Zustand stores properly connect components
- [ ] Mode switching works (Edit <-> Batch)
- [ ] Keyboard shortcuts registered (24+ bindings)
- [ ] Tauri events wiring scaffolded

## Tests
- [ ] Store unit tests pass
- [ ] Widget component tests pass
- [ ] TypeScript strict mode clean
