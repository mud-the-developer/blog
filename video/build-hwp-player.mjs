import { readFileSync } from 'node:fs';
import { build } from 'esbuild';

const license = (pkg, file) => readFileSync(new URL(file, import.meta.resolve(`${pkg}/package.json`)), 'utf8');
await build({
  absWorkingDir: import.meta.dirname,
  entryPoints: ['src/HwpFormPlayer.tsx'],
  outfile: '../static/media/hwp-form-player.mjs',
  bundle: true,
  format: 'esm',
  target: 'es2022',
  minify: true,
  define: { 'process.env.NODE_ENV': '"production"' },
  banner: { js: `/*! Generated from video/src/HwpFormPlayer.tsx.\nReact, React DOM and Scheduler:\n${license('react', 'LICENSE')}\nRemotion and Remotion Player:\n${license('remotion', 'LICENSE.md')}\n*/` },
});
