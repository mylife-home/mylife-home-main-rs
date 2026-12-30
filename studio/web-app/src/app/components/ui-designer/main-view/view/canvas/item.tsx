import React, { FunctionComponent, PropsWithChildren } from 'react';
import { styled, CSSObject } from '@mui/material/styles';
import Box from '@mui/material/Box';

import { useMoveable, useResizable } from './dnd';
import { Position, Size, ResizeDirection } from './types';

export interface CanvasItemProps {
  type?: 'control' | 'template-instance';
  id?: string | null;

  selected: boolean;
  onSelect: () => void;

  size: Size;
  onResize?: (size: Size) => void;
  // no position => not movable, else type, id and onMove are needed too
  position?: Position;
  onMove?: (position: Position) => void;
}

const Resizable = styled('div')({
  position: 'relative',
});

const CanvasItem: FunctionComponent<PropsWithChildren<CanvasItemProps>> = ({ children, type, id = null, size, onResize, position, onMove, selected, onSelect }) => {
  const onMouseDown = (e: { stopPropagation: () => void }) => {
    e.stopPropagation();
    onSelect();
  };

  const content = onResize ? (
    <ResizableItem id={id} size={size} onResize={onResize}>
      {children}
    </ResizableItem>
  ) : (
    <Resizable style={{ width: size.width, height: size.height }}>
      {children}
    </Resizable>
  );

  if(position && type && id && onMove) {
    return (
      <MoveableItem type={type} id={id} onMouseDown={onMouseDown} position={position} onMove={onMove}>
        {content}
      </MoveableItem>
    );
  } else {
    return (
      <div onMouseDown={onMouseDown}>
        {content}
      </div>
    );
  }
};

export default CanvasItem;

interface MoveableItemProps {
  type: 'control' | 'template-instance';
  id: string;
  position: Position;
  onMove: (position: Position) => void;
  onMouseDown: (e: React.MouseEvent) => void;
}

const MoveableItem: FunctionComponent<PropsWithChildren<MoveableItemProps>> = ({ type, id, position, onMove, onMouseDown, children }) => {
  const { ref, isMoving } = useMoveable(type, id, position, onMove);

  return (
    <Box sx={{ position: 'absolute' }} ref={ref} style={{ left: position.x, top: position.y, opacity: isMoving ? 0 : 1 }} onMouseDown={onMouseDown}>
      {children}
    </Box>
  );
};

interface ResizableItemProps {
  id: string | null;
  size: Size;
  onResize: (size: Size) => void;
}

const ResizableItem: FunctionComponent<PropsWithChildren<ResizableItemProps>> = ({ id, size, onResize, children }) => {
  const right = useResizable(id, 'right', size, onResize);
  const bottom = useResizable(id, 'bottom', size, onResize);
  const bottomRight = useResizable(id, 'bottomRight', size, onResize);

  const isResizing = right.isResizing || bottom.isResizing || bottomRight.isResizing;

  return (
    <Resizable style={{ width: size.width, height: size.height, opacity: isResizing ? 0 : 1 }}>
      {children}
      <Resizer ref={right.resizerRef} direction='right'/>
      <Resizer ref={bottom.resizerRef} direction='bottom'/>
      <Resizer ref={bottomRight.resizerRef} direction='bottomRight'/>
    </Resizable>
  );
};

const RESIZER_WIDTH = 5; // on each side

const RESIZER_STYLES: { [direction in ResizeDirection]: CSSObject } = {
  bottom: {
    height: RESIZER_WIDTH * 2,
    bottom: -RESIZER_WIDTH,

    left: 0,
    right: RESIZER_WIDTH,

    cursor: 'row-resize',
  },
  right: {
    width: RESIZER_WIDTH * 2,
    right: -RESIZER_WIDTH,

    top: 0,
    bottom: RESIZER_WIDTH,

    cursor: 'col-resize',
  },
  bottomRight: {
    height: RESIZER_WIDTH * 2,
    width: RESIZER_WIDTH * 2,

    right: -RESIZER_WIDTH,
    bottom: -RESIZER_WIDTH,

    cursor: 'se-resize',
  },
};

const Resizer = styled('div', { shouldForwardProp: (prop) => prop !== 'direction' })<{ direction: ResizeDirection }>(({ direction }) => ({
  position: 'absolute',
  userSelect: 'none',
  ...RESIZER_STYLES[direction],
}));
