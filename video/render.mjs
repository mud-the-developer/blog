import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const demos = new Map([
  ['mwc26', ['Mwc26AiRanDemo', 'mwc26-ai-ran-beamforming', 432]],
  ['mwc25', ['Mwc25DrlDemo', 'mwc25-drl-beamforming', 424]],
  ['cfp', ['CfpPipelineDemo', 'cfp-radar-system', 421]],
  ['news', ['AiNewsDigestDemo', 'ai-news-digest-system', 380]],
  ['mudplot', ['MudplotDemo', 'mudplot', 395]],
  ['rusty-note', ['RustyNoteDemo', 'rusty-note', 420]],
  ['fido2', ['LicheeRvFido2Demo', 'licheerv-nano-fido2', 495]],
  ['hwp', ['HwpEditorDemo', 'hwp-editor-public', 430]],
  ['niri', ['NiriDesktopSuiteDemo', 'niri-desktop-suite', 475]],
]);

const [project = 'all', appearance = 'both', framing = 'both'] = process.argv.slice(2);
if ((project !== 'all' && !demos.has(project)) || !['both', 'light', 'dark'].includes(appearance)
    || !['both', 'wide', 'compact'].includes(framing)) {
  throw new Error('Usage: node render.mjs <all|project> [both|light|dark] [both|wide|compact]');
}
if (project === 'all' || project === 'hwp') await import('./build-hwp-player.mjs');

const cli = fileURLToPath(new URL('remotion-cli.js', import.meta.resolve('@remotion/cli/package.json')));
for (const [key, [composition, slug, posterFrame]] of demos) {
  if (project !== 'all' && project !== key) continue;
  for (const theme of appearance === 'both' ? ['light', 'dark'] : [appearance]) {
    for (const layout of framing === 'both' ? ['wide', 'compact'] : [framing]) {
      const id = layout === 'compact' ? `${composition}-Compact` : composition;
      const stem = `../static/media/${slug}${layout === 'compact' ? '-compact' : ''}${theme === 'dark' ? '-dark' : ''}`;
      const render = (command, output, ...flags) => execFileSync(process.execPath, [
        cli, command, 'src/index.ts', id, output, '--scale=1.5', `--props=${JSON.stringify({ theme })}`, ...flags,
      ], { cwd: import.meta.dirname, stdio: 'inherit' });

      render('still', `${stem}-poster.png`, `--frame=${posterFrame}`);
      render('render', `${stem}.mp4`, '--codec=h264', '--crf=21', '--pixel-format=yuv420p');
    }
  }
}
