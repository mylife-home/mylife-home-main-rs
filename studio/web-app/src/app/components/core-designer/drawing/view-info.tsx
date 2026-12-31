import { FunctionComponent, PropsWithChildren, createContext, useState, useMemo, useContext, useCallback } from 'react';
import { LAYER_SIZE } from './defs';
import { Rectangle } from './types';

interface Viewport {
  x: number;
  y: number;
  width: number;
  height: number;
  scale: number;
}

interface Size {
  width: number;
  height: number;
}

type ViewportUpdateCallback = (viewInfo: ViewInfo) => { x?: number; y?: number; scale?: number; } | undefined; // undefined if nothing changes

export interface ViewInfo {
  viewport: Viewport;
  container: Size
}

interface ViewInfoContextProps {
  viewInfo: ViewInfo;
  updateViewport: (callback: ViewportUpdateCallback) => void;
  setViewContainer: (container: Size) => void;
}

export const ViewInfoContext = createContext<ViewInfoContextProps>(null!); // always read under a provider

export function useViewInfo() {
  return useContext(ViewInfoContext);
}

/**
 * Part of the layer to draw: the viewport, extended to a coarse grid.
 * It seldom changes while the viewport moves, so its readers seldom render.
 */
export const DrawnAreaContext = createContext<Rectangle>(null!); // always read under a provider

export function useDrawnArea() {
  return useContext(DrawnAreaContext);
}

const DEFAULT: ViewInfo = {
  viewport: {
    x: 0,
    y: 0,
    width: 0,
    height: 0,
    scale: 1
  },
  container: {
    width: 0,
    height: 0,
  }
};

export const ViewInfoProvider: FunctionComponent<PropsWithChildren> = ({ children }) => {
  const [viewInfo, setViewInfo] = useState(DEFAULT);

  const updateViewport = useCallback((callback: ViewportUpdateCallback) => setViewInfo(viewInfo => {
    const data = callback(viewInfo);
    if (!data) {
      return viewInfo;
    }

    const { container } = viewInfo;
    const viewport = fitViewport({ ...viewInfo.viewport, ...deleteNullProps(data) }, container);
    return { container, viewport };
  }), [setViewInfo]);

  const setViewContainer = useCallback((container: Size) => setViewInfo(viewInfo => {
    const viewport = fitViewport(viewInfo.viewport, container);
    return { container, viewport };
  }), [setViewInfo]);

  const drawnArea = useComputeDrawnArea(viewInfo.viewport);
  const contextProps = useMemo(() => ({ viewInfo, updateViewport, setViewContainer }), [viewInfo, updateViewport, setViewContainer]);

  return (
    <ViewInfoContext.Provider value={contextProps}>
      <DrawnAreaContext.Provider value={drawnArea}>
        {children}
      </DrawnAreaContext.Provider>
    </ViewInfoContext.Provider>
  );
};

function useComputeDrawnArea(viewport: Viewport): Rectangle {
  const size = Math.max(viewport.width, viewport.height, 1);
  // Zoomed out, the whole layer. Else a power of 2, so that zooming does not change it at each step
  const step = size > LAYER_SIZE / 2 ? LAYER_SIZE : Math.pow(2, Math.ceil(Math.log2(size)) - 1);
  const left = Math.floor(viewport.x / step) * step;
  const top = Math.floor(viewport.y / step) * step;
  const right = Math.ceil((viewport.x + viewport.width) / step) * step;
  const bottom = Math.ceil((viewport.y + viewport.height) / step) * step;

  return useMemo(() => ({ x: left, y: top, width: right - left, height: bottom - top }), [left, top, right, bottom]);
}

// The viewport is the part of the layer seen through the container
function fitViewport(viewport: Viewport, container: Size): Viewport {
  const result = {
    ...viewport,
    width: container.width / viewport.scale,
    height: container.height / viewport.scale,
  };

  lockViewport(result);
  return result;
}

function lockViewport(viewport: Viewport) {
  if (viewport.x + viewport.width > LAYER_SIZE) {
    viewport.x = LAYER_SIZE - viewport.width;
  }

  if (viewport.y + viewport.height > LAYER_SIZE) {
    viewport.y = LAYER_SIZE - viewport.height;
  }

  // do this after, in case width/height > LAYER_SIZE
  if (viewport.x < 0) {
    viewport.x = 0;
  }

  if (viewport.y < 0) {
    viewport.y = 0;
  }
}

function deleteNullProps<T extends {}>(obj: T): T {
  const ret: any = {};
  for(const [key, value] of Object.entries(obj)) {
    if(value != null) {
      ret[key] = value;
    }
  }
  return ret;
}