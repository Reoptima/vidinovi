// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

import { useState } from 'react';
import { t } from './i18n';
import { liveRequest } from './liveRuntime';
import { overlaySettings, type OverlaySettings } from './overlayModel';
import './liveOverlay.css';

export function OverlayJournal({ overlay, onChange }: { overlay: OverlaySettings; onChange: (overlay: OverlaySettings) => void }) {
  const [said, setSaid] = useState<string | null>(null);
  const save = () => {
    setSaid(t('overlay-journal-saving'));
    liveRequest<{ file: string }>('/overlay-journal', { method: 'POST' })
      .then((r) => setSaid(t('overlay-journal-saved-to-the-desktop-file', { file: r.file })), (e: Error) => setSaid(e.message));
  };
  return <div className="ov-key-setting ov-journal">
    <label className="ov-journal-switch"><input type="checkbox" role="switch" checked={overlay.journal}
      onChange={(e) => onChange(overlaySettings({ ...overlay, journal: e.target.checked }))} />
      <span className="ov-key-head">{t('overlay-journal-write-a-log-for-an')}</span></label>
    <small>{t('overlay-journal-the-overlay-writes-down-what')}</small>
    <small>{t('overlay-journal-turn-it-on-repeat-in')}</small>
    <span className="ov-key-buttons"><button type="button" className="secondary" onClick={save}>{t('overlay-journal-save-the-log-to-the')}</button>
      {said && <small role="status">{said}</small>}</span>
  </div>;
}
