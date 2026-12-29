import React, { FunctionComponent, ReactNode, useRef } from 'react';
import { AutoSizer as BaseAutoSizer } from 'react-virtualized-auto-sizer';

export interface Size {
  width: number;
  height: number;
}

// Gives its children the size of the parent element.
// A hidden tab has no size: the last known one is kept, so that its content stays mounted.
const AutoSizer: FunctionComponent<{ children: (size: Size) => ReactNode }> = ({ children }) => {
  const lastSize = useRef<Size>(null);

  return (
    <BaseAutoSizer
      renderProp={({ width, height }) => {
        if (width && height) {
          lastSize.current = { width, height };
        }

        // The content takes no space, else the parent could not become smaller than it
        return lastSize.current && (
          <div style={{ width: 0, height: 0, overflow: 'visible' }}>
            {children(lastSize.current)}
          </div>
        );
      }}
    />
  );
};

export default AutoSizer;
