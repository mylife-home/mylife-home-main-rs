import { FunctionComponent, PropsWithChildren, createContext, useState, useMemo, useContext, useCallback } from 'react';
import { LAYER_SIZE } from './defs';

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

  const contextProps = useMemo(() => ({ viewInfo, updateViewport, setViewContainer }), [viewInfo, updateViewport, setViewContainer]);

  return (
    <ViewInfoContext.Provider value={contextProps}>
      {children}
    </ViewInfoContext.Provider>
  );
};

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