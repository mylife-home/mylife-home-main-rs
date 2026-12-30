import React, { FunctionComponent, PropsWithChildren, createContext, useRef, useContext, useCallback } from 'react';
import Box from '@mui/material/Box';

const CanvasContainerContext = createContext<React.RefObject<HTMLDivElement | null>>(null!); // always read under a provider

export const CanvasContainerContextProvider: FunctionComponent<PropsWithChildren> = ({ children }) => {
  const containerRef = useRef<HTMLDivElement>(null);

  return (
    <CanvasContainerContext.Provider value={containerRef}>
      {children}
    </CanvasContainerContext.Provider>
  );
}

export const CanvasContainer: FunctionComponent<PropsWithChildren> = ({ children }) => {
  const containerRef = useContext(CanvasContainerContext);
  return (
    <Box ref={containerRef} sx={{ position: 'relative' /* CanvasItem is absolute */, m: 2.5 }}>
      {children}
    </Box>
  );
};

export function useContainerRect() {
  const containerRef = useContext(CanvasContainerContext);
  return useCallback(() => {
    // only read while dragging, so the container is mounted
    const { left, top, width, height } = containerRef.current!.getBoundingClientRect();
    return { left, top, width, height };
  }, [containerRef.current]);
}
