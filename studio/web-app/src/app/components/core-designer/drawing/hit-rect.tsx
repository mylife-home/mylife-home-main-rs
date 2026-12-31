import { FunctionComponent } from 'react';

import { Konva, Shape, KonvaNodeEvents } from './konva';

export interface HitRectProps extends KonvaNodeEvents {
  y?: number;
  width: number;
  height: number;
  draggable?: boolean;
}

/** Rectangle which only receives the mouse events, nothing is drawn on the screen */
const HitRect: FunctionComponent<HitRectProps> = (props) => (
  <Shape {...props} hitFunc={drawHit} />
);

export default HitRect;

function drawHit(context: Konva.Context, shape: Konva.Shape) {
  context.beginPath();
  context.rect(0, 0, shape.width(), shape.height());
  context.closePath();
  context.fillStrokeShape(shape);
}
