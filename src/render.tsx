import React from 'react';
import ReactDOM from 'react-dom/client';
import CertMindForm from './application';

import { createRoot } from 'react-dom/client';
import { BrowserRouter } from 'react-router';

import { ChakraProvider, defaultSystem } from '@chakra-ui/react';
import { css } from '@emotion/css';

import "bootswatch/dist/lux/bootstrap.css"
//import "bootswatch/dist/slate/bootstrap.css"
//import "bootswatch/dist/minty/bootstrap.css"
import "./base.css"

export const render = (
  id: string,
  Component: React.FunctionComponent,
  props: object,
) => {
  const root = createRoot(document.getElementById(id));

  root.render(
    <React.StrictMode>
    <Component {...props} />
    </React.StrictMode>,
  );
};
// https://www.typescriptlang.org/docs/handbook/jsx.html

export default { render };
