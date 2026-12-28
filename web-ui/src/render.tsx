import React from 'react';
import { createRoot } from 'react-dom/client';
import { BrowserRouter } from 'react-router';

import { css } from '@emotion/react';

import "bootswatch/dist/lux/bootstrap.css"
import './base.css';

export const render = (
  id: string,
  Component: React.FunctionComponent,
  props: object,
) => {
  const root = createRoot(document.getElementById(id));

  root.render(
    <div
      className={css`
        min-height: 500px;
        min-width: 700px;
        height: 500px;
        width: 700px;
        height: 100%;
      `}
    >
      <React.StrictMode>
        <Component {...props} />
      </React.StrictMode>
      ,
    </div>,
  );
};
// https://www.typescriptlang.org/docs/handbook/jsx.html

export default { render };
