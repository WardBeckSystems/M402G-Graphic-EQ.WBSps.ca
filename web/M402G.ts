/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M402G Graphic Equalizer (DSP (Digital Signal Processing) audit 2026-12-13, issue 126; was GEQ-31),
 * three modules wide:
 *
 *   curve      what the 31 bells sum to, ±15 decibels, 20 hertz … 20 kilohertz (the faders' reading at each centre)
 *   faders     31, on the ISO (International Organization for Standardization) third-octave centres 20 hertz …
 *              20 kilohertz, ±12 decibels; the centre reads its fader
 *   FLAT       the white key: every fader to 0
 *   IN         the red key: in / out (out: straight through)
 *
 * The DSP is this repository's rust/ (wbs-graphic-eq), the insert "M402G" in Ward-Beck-Plugin-Core/inserts, run by
 * the Audio Tap (/api/racks; and in each PA (Public Address) zone of a place, PLACE.STAGE.WBSps.ca venues zones.rs).
 *
 * Why a separate file: each module face has its own file. Used by: index.ts; the LOUDSPEAKERS view (MONITORING).
 */

import type { InsertFace, Panel, PanelItem, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { curveSvg } from '../../src/modules/eq-curve';
import './M402G.css';

/** The 31 centres, hertz. Why: the bands of rust/src/lib.rs (`CENTRES`, the third octaves). */
export const CENTRES = [20, 25, 31.5, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000,
  2500, 3150, 4000, 5000, 6300, 8000, 10000, 12500, 16000, 20000];
/** The quality factor of every bell. Why: rust/src/lib.rs `QUALITY_FACTOR` (the curve is drawn with it). */
const QUALITY_FACTOR = 2.5;
/** Three module widths, millimetres. Why: 31 faders (issue 126: "sliders"; `WBS-NUMBERS`: a graphic equaliser may be
 *  2 … 4 wide). */
const PANEL_WIDTH = 3 * 55.49;
/** The first and last fader's horizontal position, millimetres. */
const FIRST_FADER = 15, LAST_FADER = PANEL_WIDTH - 7;
/** The faders' travel and middle, millimetres. */
const TRAVEL = 70, MIDDLE = 100;

/** Gives the name of a centre as on the panel: 31.5, 1k, 12.5k. */
const frequencyName = (frequency: number) => (frequency >= 1000 ? `${frequency / 1000}k` : String(frequency));

/** The 31 faders and their names. Why: the faders are panel items, the first with the scale. */
const faders: PanelItem[] = CENTRES.flatMap((frequency, band): PanelItem[] => {
  const horizontal = FIRST_FADER + ((LAST_FADER - FIRST_FADER) * band) / (CENTRES.length - 1);
  return [
    { kind: 'knob', key: `g${band + 1}`, label: `${frequencyName(frequency)} Hz`, at: [horizontal, MIDDLE], diameter: 3.6, fader: TRAVEL, minimum: -12, maximum: 12, step: 0.5, unit: 'dB',
      ticks: band ? 1 : 5, scale: band ? [] : [[-12, '-12'], [-6, '-6'], [0, '0'], [6, '+6'], [12, '+12']] },
    { kind: 'text', at: [horizontal, band % 2 ? 57.5 : 60.5], text: frequencyName(frequency), size: 1.7 },
  ];
});

/** The M402G panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'curve', at: [PANEL_WIDTH / 2, 170], width: PANEL_WIDTH - 14 },
    ...faders,
    { kind: 'text', at: [FIRST_FADER - 8, 54.5], text: 'Hz', size: 1.9 },
    { kind: 'push', key: 'flat', label: 'FLAT (every fader to 0)', at: [PANEL_WIDTH / 2 - 22, 36], diameter: 8, colour: 'white' },
    { kind: 'text', at: [PANEL_WIDTH / 2 - 22, 29], text: 'FLAT', size: 2.2 },
    { kind: 'led', label: 'IN', at: [PANEL_WIDTH / 2 + 22, 46], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [PANEL_WIDTH / 2 + 22, 46], to: [PANEL_WIDTH / 2 + 22, 36] },
    { kind: 'push', key: 'insert', label: 'IN (lit: equalising)', at: [PANEL_WIDTH / 2 + 22, 36], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's `EQ` / `INS`)
    keyName('GEQ', [PANEL_WIDTH / 2 + 22, 36]),
  ],
};

/** Makes an M402G face with id `id`. Why: the LOUDSPEAKERS view puts one under each public address zone's rack. */
export function m402g(id: string): InsertFace {
  return {
    id, label: 'GRAPHIC EQUALIZER', groups: [], panel: PANEL, units: 3,
    html: (settings: Record<string, Setting>) => {
      const gains = ((settings as unknown as { gains?: number[] }).gains ?? []);
      const bands = CENTRES.map((centre, band) => ({ shape: 'bell', hz: centre, q: QUALITY_FACTOR, gain_db: gains[band] ?? 0 }));
      return { curve: `<div class="peq-curve geq-curve">${curveSvg(bands, 15)}</div>` };
    },
  };
}
