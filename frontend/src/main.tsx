import React from 'react';
import ReactDOM from 'react-dom/client';
import { App } from './App';
import { FluentProvider, webDarkTheme } from '@fluentui/react-components';
import './styles/tokens.css';
import './styles/theme.css';

const rootElement = document.getElementById('root');
if (!rootElement) throw new Error('Root element not found');

ReactDOM.createRoot(rootElement).render(
  <React.StrictMode>
    <FluentProvider theme={webDarkTheme}>
      <App />
    </FluentProvider>
  </React.StrictMode>,
);
