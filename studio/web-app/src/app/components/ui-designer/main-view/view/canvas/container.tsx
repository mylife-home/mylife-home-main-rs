import React, { FunctionComponent, PropsWithChildren, createContext, useRef, useContext, useCallback } from 'react';
import Box from '@mui/material/Box';

const CanvasContainerContext = createContext<React.MutableRefObject<HTMLDivElement>>(null);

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
    const { left, top, width, height } = containerRef.current.getBoundingClientRect();
    return { left, top, width, height };
  }, [containerRef.current]);
}
