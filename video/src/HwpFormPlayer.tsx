import React, { useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { Player, type PlayerRef } from '@remotion/player';
import { EXAMPLE_POINT, HWP_EDITOR_DURATION, HWP_RESULT_FRAME, HwpEditorDemo } from './HwpEditorDemo';

type Appearance = { theme: 'light' | 'dark'; compact: boolean };
type Preferences = Appearance & { active: boolean; session: number };
type Draft = { text: string; tooWide: boolean };
type View = 'original' | 'edit' | 'replay';

function FormPlayer({ theme, compact, active, session }: Preferences) {
  const [edit, setEdit] = useState<Draft>({ text: EXAMPLE_POINT, tooWide: false });
  // Native details may coalesce a close/reopen. Keep the text; give every opening a fresh clock.
  return active ? <FormSession key={session} theme={theme} compact={compact} edit={edit}
    onEdit={(text, fits) => setEdit({ text, tooWide: !fits })} /> : null;
}

function FormSession({ theme, compact, edit, onEdit }: Appearance & {
  edit: Draft; onEdit: (text: string, fits: boolean) => void;
}) {
  const player = useRef<PlayerRef>(null);
  const [view, setView] = useState<View>('edit');
  useEffect(() => {
    const current = player.current;
    const ended = () => setView('edit');
    current?.addEventListener('ended', ended);
    return () => current?.removeEventListener('ended', ended);
  }, []);
  function compare(next: 'original' | 'edit') {
    player.current?.pause();
    player.current?.seekTo(next === 'original' ? 0 : HWP_RESULT_FRAME);
    setView(next);
  }
  return <>
    <Player ref={player} component={HwpEditorDemo} durationInFrames={HWP_EDITOR_DURATION} fps={30}
      compositionWidth={compact ? 640 : 1280} compositionHeight={compact ? 640 : 720}
      inputProps={{ theme, revision: edit.text, tooWide: edit.tooWide, onEdit: view === 'edit' ? onEdit : undefined }}
      style={{ width: '100%', borderRadius: 10, overflow: 'hidden' }}
      initialFrame={view === 'original' ? 0 : HWP_RESULT_FRAME} moveToBeginningWhenEnded={false}
      allowFullscreen={false} clickToPlay={false} spaceKeyToPlayOrPause={false} initiallyMuted numberOfSharedAudioTags={0}
      acknowledgeRemotionLicense
      errorFallback={() => <p role="alert">The live form could not be displayed. Close it to watch the walkthrough.</p>} />
    <div className="hwp-form-help" id="hwp-edit-help" role="status">{view === 'original' ? 'Original form. Select Your edit to return to your working copy.'
      : view === 'replay' ? 'Replaying your change on the same form.'
      : edit.tooWide ? 'Too wide for this cell. Shorten the text to replay your edit; the row keeps its height.'
      : 'Meeting point: up to 12 characters. Compare the grid and signature line with the original.'}</div>
    <fieldset className="hwp-form-tools">
      <legend>Compare the form</legend>
      <label><input type="radio" name="hwp-form-view" checked={view === 'original'} onChange={() => compare('original')} />Original</label>
      <label><input type="radio" name="hwp-form-view" checked={view === 'edit'} onChange={() => compare('edit')} />Your edit</label>
      <button type="button" disabled={edit.tooWide} onClick={(event) => {
        if (view === 'replay') { compare('edit'); return; }
        setView('replay');
        player.current?.seekTo(0);
        player.current?.play(event);
      }}>{view === 'replay' ? 'Stop replay' : 'Replay edit'}</button>
    </fieldset>
  </>;
}

export function mountFormPlayer(container: HTMLElement) {
  const root = createRoot(container);
  return (prefs: Preferences) => root.render(<FormPlayer {...prefs} />);
}
