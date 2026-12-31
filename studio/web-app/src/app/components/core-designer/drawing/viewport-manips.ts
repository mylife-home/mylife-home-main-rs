import { useCallback, RefObject } from 'react';
import { useViewInfo, ViewInfo } from './view-info';
import { Point, Rectangle } from './types';
import { Konva } from './konva';

const SCALE_BY = 1.1;

export function usePosition() {
  const { updateViewport } = useViewInfo();

  const setLayerPosition = useCallback((layerPosition: Point) => updateViewport(viewInfo => {
    const { viewport } = viewInfo;

    return {
      x: layerPosition.x - viewport.width / 2,
      y: layerPosition.y - viewport.height / 2
    };

  }), [updateViewport]);

  const setContainerPosition = useCallback((containerPosition: Point) => updateViewport(viewInfo => {
    const { scale } = viewInfo.viewport;
    return { x: containerPosition.x / scale, y: containerPosition.y / scale };
  }), [updateViewport]);

  return { setLayerPosition, setContainerPosition };
}

export function useZoom() {
  const { viewInfo, updateViewport } = useViewInfo();

  const zoom = Math.round(viewInfo.viewport.scale * 100);

  const updateScale = useCallback((callback: (viewInfo: ViewInfo) => { scale: number, origin: Point }) => updateViewport(viewInfo => {
    const { scale, origin } = callback(viewInfo);
    const { viewport } = viewInfo;

    const oldScale = viewport.scale;
    const newScale = lockScale(scale);

    if (oldScale === newScale) {
      return;
    }

    const layerOrigin = {
      x: viewport.x + origin.x / oldScale,
      y: viewport.y + origin.y / oldScale,
    };

    return {
      x: layerOrigin.x - origin.x / newScale,
      y: layerOrigin.y - origin.y / newScale,
      scale: newScale
    };

  }), [updateViewport]);

  const slideZoom = useCallback((value: number) => updateScale(viewInfo => ({ 
    scale: value / 100,
    origin: {
      x: viewInfo.container.width / 2,
      y: viewInfo.container.height / 2,
    }
  })), [updateScale]);

  const wheelZoom = useCallback((pointer: Point, delta: number) => updateScale(viewInfo => { 
    const oldScale = viewInfo.viewport.scale;
    const scale = delta > 0 ? oldScale / SCALE_BY : oldScale * SCALE_BY;
    return { scale, origin: pointer };
  }), [updateScale]);

  return { zoom, wheelZoom, slideZoom };
}

function lockScale(value: number) {
  if(value < 0.1) {
    return 0.1;
  }

  if(value > 1) {
    return 1;
  }

  return value;
}

/** Convert a position on the page into a position on the layer. */
export function useCursorPositionConverter(stageRef: RefObject<Konva.Stage | null>) {
  return useCallback((pointer: Point): Point => {
    const stage = stageRef.current!; // only used on mouse events of the stage
    const rect = stage.container().getBoundingClientRect();

    return {
      x: (pointer.x - rect.x - stage.x()) / stage.scaleX(),
      y: (pointer.y - rect.y - stage.y()) / stage.scaleY(),
    };
  }, [stageRef]);
}

export function isRectInArea(area: Rectangle, rect: Rectangle) {
  return rect.x + rect.width >= area.x && rect.x <= area.x + area.width
    && rect.y + rect.height >= area.y && rect.y <= area.y + area.height;
}

export function isLineInArea(area: Rectangle, p1: Point, p2: Point) {
  if (isPointInArea(area, p1) || isPointInArea(area, p2)) {
    return true;
  }

  const line: Line = { p1, p2 };

  const topLeft: Point = { x: area.x, y: area.y };
  const topRight: Point = { x: area.x + area.width, y: area.y };
  const bottomLeft: Point = { x: area.x, y: area.y + area.height };
  const bottomRight: Point = { x: area.x + area.width, y: area.y + area.height };

  return (intersect(line, { p1: topLeft, p2: topRight })
    || intersect(line, { p1: topRight, p2: bottomRight })
    || intersect(line, { p1: bottomRight, p2: bottomLeft })
    || intersect(line, { p1: bottomLeft, p2: topLeft }));
}

function isPointInArea(area: Rectangle, point: Point) {
  return point.x >= area.x && point.x <= area.x + area.width
    && point.y >= area.y && point.y <= area.y + area.height;
}

interface Line {
  p1: Point;
  p2: Point;
}

type Direction = 'colinear' | 'anti-clockwise' | 'clockwise';

// https://www.tutorialspoint.com/Check-if-two-line-segments-intersect

function direction(a: Point, b: Point, c: Point): Direction {
  const val = (b.y - a.y) * (c.x - b.x) - (b.x - a.x) * (c.y - b.y);
  if (val == 0) {
    return 'colinear';
  } else if (val < 0) {
    return 'anti-clockwise';
  } else {
    return 'clockwise';
  }
}

function intersect(l1: Line, l2: Line) {
  //four direction for two lines and points of other line
  const dir1 = direction(l1.p1, l1.p2, l2.p1);
  const dir2 = direction(l1.p1, l1.p2, l2.p2);
  const dir3 = direction(l2.p1, l2.p2, l1.p1);
  const dir4 = direction(l2.p1, l2.p2, l1.p2);

  return dir1 != dir2 && dir3 != dir4;
}