import { FunctionComponent, RefObject, createContext, useContext, useLayoutEffect, useRef } from 'react';

import { Konva, Group, KonvaNodeEvents } from './konva';

export interface Bounds {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** Part of the layer being drawn, null for everything. A ref, as it changes on each move without any render. */
export const DrawnBoundsContext = createContext<RefObject<Bounds | null>>({ current: null });

type CulledGroupProps = Konva.GroupConfig & KonvaNodeEvents & { x: number; y: number; width: number; height: number; };

/** Group which is not drawn when it is out of the drawn bounds */
const CulledGroup: FunctionComponent<CulledGroupProps> = (props) => {
  const ref = useRef<Konva.Group>(null);
  const boundsRef = useContext(DrawnBoundsContext);

  useLayoutEffect(() => {
    const group = ref.current!;
    const drawScene = group.drawScene;
    const drawHit = group.drawHit;

    group.drawScene = (canvas, top) => isDrawn(group, boundsRef.current) ? drawScene.call(group, canvas, top) : group;
    group.drawHit = (canvas, top) => isDrawn(group, boundsRef.current) ? drawHit.call(group, canvas, top) : group;
  }, []);

  return (
    <Group {...props} ref={ref} />
  );
};

export default CulledGroup;

function isDrawn(group: Konva.Group, bounds: Bounds | null) {
  if (!bounds) {
    return true;
  }

  const { x, y, width, height } = group.attrs;
  return x + width >= bounds.left && x <= bounds.right && y + height >= bounds.top && y <= bounds.bottom;
}
