import { makeStyles } from '@fluentui/react-components';
import { ResizablePanel } from '../components/layout/ResizablePanel';
import { Splitter } from '../components/layout/Splitter';
import { FilmstripPanel } from '../components/filmstrip/FilmstripPanel';
import { PluginBrowser } from '../components/plugin-browser/PluginBrowser';
import { PipelineEditor } from '../components/pipeline/PipelineEditor';
import { PreviewView } from '../components/preview/PreviewView';
import { ParameterPanel } from '../components/panel/ParameterPanel';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
  },
  centerArea: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    minWidth: 0,
  },
  leftSidebar: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
  },
});

export function DevelopView() {
  const styles = useStyles();

  return (
    <div className={styles.container}>
      <ResizablePanel side="left" defaultSize={272} minSize={180} maxSize={400} storageKey="filmstrip-width">
        <div className={styles.leftSidebar}>
          <FilmstripPanel />
          <PluginBrowser onClose={() => {}} />
        </div>
      </ResizablePanel>

      <div className={styles.centerArea}>
        <PipelineEditor />
        <Splitter direction="vertical" onResize={() => {}} />
        <PreviewView />
      </div>

      <ResizablePanel side="right" defaultSize={440} minSize={280} maxSize={600} storageKey="panel-width">
        <ParameterPanel />
      </ResizablePanel>
    </div>
  );
}
