import { createLogger, defineConfig } from '@rsbuild/core';
import { pluginBabel } from '@rsbuild/plugin-babel';
import { pluginReact } from '@rsbuild/plugin-react';
import { pluginTailwindcss } from '@rsbuild/plugin-tailwindcss';
import { rspack } from '@rspack/core';
import { generateSecret } from 'otplib';
import { pluginCopy } from 'rsbuild-plugin-copy';

// ~/projects/personal/chrome-extensions/twotab/public/ttf/saira/static/
const templates = {
  "certmint-certificate-authority": {
    html: './src/html/certmint-form-ca.html',
    tsx: './src/pages/certmint-form-ca.tsx',
  },
  "certmint-self-signed": {
    html: './src/html/certmint-form-self-signed.html',
    tsx: './src/pages/certmint-form-self-signed.tsx',
  },
  "certmint-ca-issued": {
    html: './src/html/certmint-form-ca-issued.html',
    tsx: './src/pages/certmint-form-ca-issued.tsx',
  },
  // application: {
  //   html: './src/html/application.html',
  //   tsx: './src/pages/application.tsx',
  // },
};
const templateConfig = (entryName, configKey) =>
  templates[entryName][configKey];

String.prototype.ansiRgb = function (params = {}) {
  const config = { reset: false, fg: null, bg: null, ...params };

  const sequences = { fg: '', bg: '', reset: false };

  try {
    let {
      fg: [red, green, blue],
    } = params;
    sequences.fg = `\x1b[1;38;2;${red};${green};${blue}m`;
  } catch (e) {}

  try {
    let {
      bg: [red, green, blue],
    } = params;
    sequences.bg = `\x1b[1;48;2;${red};${green};${blue}m`;
  } catch (e) {}
};

const logger = createLogger({
  level: 'info',
});

// Docs: https://rsbuild.rs/config/
export default defineConfig(() => {
  const secret = generateSecret();
  const mountId = 'root';
  console.log('\x1b[2J\x1b[3J\x1b[H');

  return {
    // mode: 'production',
    rules: [
      {
        test: /\.css$/,
        use: ['postcss-loader'],
        type: 'css',
      },
      {
        test: /\.ttf$/,
        type: 'asset',
      },
    ],
    html: {
      mountId,
      outputStructure: 'flat',
      scriptLoading: 'defer',
      template({ entryName }) {
        const template_path = templateConfig(entryName, 'html');
        if (!template_path) {
          const keys = (k) => {
            return Object.keys(templates).map(
              (k) => `\x1b[0m\x1b[1;38;2;240;79;120m${k}\x1b[0m`,
            );
          };

          const last = keys.length - 1;
          const validChoices = [
            [...keys].splice(0, last).join(', '),
            'and',
            keys(last),
          ].join(' ');
          throw new ReferenceError(
            `Invalid entry name: "${entryName}" does not exist. Valid entry names are ${validChoices}`,
          );
        }
      },
      templateParameters: {
        authSeed: secret,
        mountId,
        htmlTitle: 'TwoTab',
      },
      tags: [],
      favicon: './icons/favicon.ico',

      appIcon: {
        name: 'TwoTab',
        icons: [
          { src: './icons/icon-24.png', size: 24 },
          { src: './icons/icon-32.png', size: 32 },
          { src: './icons/icon-48.png', size: 48 },
          { src: './icons/icon-64.png', size: 64 },
          { src: './icons/icon-96.png', size: 96 },
          { src: './icons/icon-128.png', size: 128 },
          { src: './icons/icon-192.png', size: 192 },
          { src: './icons/icon-256.png', size: 256 },
          { src: './icons/icon-512.png', size: 512 },
        ],
      },
    },
    source: {
      entry: {
        ...Object.fromEntries(
          Object.keys(templates).map((key) => [key, templates[key].tsx]),
        ),
      },
    },
    output: {
      cleanDistPath: false,
      inlineScripts: true,
      emitAssets: true,
      // dataUriLimit: {
      //   font: 0, // 0 bytes means never inline, always emit separate TTF files
      // },
      distPath: {
        root: './dist',
        html: './',
        js: './',
        css: './',
      },
      target: 'web',
      filename: {
        html: '[name].html',
        js: '[name].js',
        css: '[name].css',
      },
    },
    // server: {
    //   port: 5357, // SW
    //   base: '/',
    // },
    dev: {
      writeToDisk: true,
      progressBar: true,
      liveReload: true,
      browserLogs: {
        stackTrace: 'full',
      },
      watchFiles: {
        paths: [
          'src/**/*.html',
          'src/**/*.json',
          'src/**/*.tsx',
          'src/**/*.ts',
          'icons/*',
        ],
      },
    },
    tools: {
      // htmlPlugin: {
      //   scriptLoading: 'blocking',
      // },
      rspack: {
        plugins: [
          new rspack.CopyRspackPlugin({
            patterns: [
              { from: './icons', to: './icons' },
            ],
          }),
        ],
      },
    },
    customLogger: logger,
    plugins: [
      // pluginCopy({
      //   patterns: [
      //     {
      //       from: './public/ttf/fonts/*.ttf',
      //       to: 'assets/fonts/[name][ext]',
      //     },
      //   ],
      // }),
      pluginReact(),
      pluginTailwindcss(),
      pluginBabel({
        include: /\.[jt]sx?$/,
        exclude: [/[\\/]node_modules[\\/]/],
        babelLoaderOptions(opts) {
          opts.plugins?.unshift('babel-plugin-react-compiler');
        },
      }),
    ],
  };
});
