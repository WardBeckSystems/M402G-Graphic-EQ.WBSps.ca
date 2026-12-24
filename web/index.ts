/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M402G Graphic Equalizer's face (M402G.ts) and its rack in MONITORING → LOUDSPEAKERS: three M402G, nine modules
 * wide, under the PA (Public Address) zones' buckets. The tenth place, the first on the left, is for a module that
 * comes before the equalizer (the M417 Ambient Compensator, XTM (Ward-Beck XTM console) issue 121): the shell hands its
 * face in, as a module repository may not import another. Each takes a zone's flow (`wbs-<place>-zone-<n>`) or any
 * flow on its RECEIVER and writes `<source>.Equalized`, which the loudspeakers' output takes (DSP (Digital Signal
 * Processing) audit 2026-12-13, issue 126: "MONITORING (loudspeakers view) and a PA-zone slot").
 *
 * Why its own repository: every module its own repository, face and DSP together (user, 2026-12-13:
 * "each deserves its own repository").
 */

import { InsertRack, type InsertFace } from '../../src/modules/insert-rack';
import { m402g } from './M402G';

export { m402g, CENTRES } from './M402G';

/** The three M402G (3 wide each). Why: exported for any view that shows them elsewhere. */
export const GRAPHIC_EQUALISER_FACES: InsertFace[] = [1, 2, 3].map((instance) => m402g(instance === 1 ? 'M402G' : `M402G.${instance}`));

/** The graphic equaliser rack (`GEQ`) under the LOUDSPEAKERS, a tab of its own: in APK.audio a tab holds two racks,
 *  and the zones' bay takes its whole height. Why: src/app.ts mounts it beside the zones' view in the same unit. */
export class GraphicEqualiserRackView {
  /** `before`: faces at the left of the equalizers, 1 module wide in all (the signal goes left to right). */
  constructor(private element: HTMLElement, private before: InsertFace[] = []) {}

  /** Draws the rack and starts its loop. */
  build(): this {
    new InsertRack(this.element, [...this.before, ...GRAPHIC_EQUALISER_FACES].map((face, index) => ({ ...face, rackBreak: index ? false : 'page' })), 'GEQ').build();
    return this;
  }
}
