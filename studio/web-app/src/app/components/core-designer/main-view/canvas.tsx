import { FunctionComponent, PropsWithChildren, useCallback, useLayoutEffect, RefObject, useState } from 'react';
import useResizeObserver from '@react-hook/resize-observer';
import Box from '@mui/material/Box';

import { Konva } from '../drawing/konva';
import { useViewInfo } from '../drawing/view-info';
import BaseCanvas from '../drawing/canvas';
import { useZoom, usePosition, useCursorPositionConverter } from '../drawing/viewport-manips';
import { useDroppable } from '../component-creation-dnd';

export interface MetaDragEvent {
  type: 'start' | 'move' | 'end';
  position: { x: number; y: number; };
}

const Canvas: FunctionComponent<PropsWithChildren<{ stageRef: RefObject<Konva.Stage | null>; onMetaDrag: (e: MetaDragEvent) => void; }>> = ({ stageRef, onMetaDrag, children }) => {
  const ref = useDroppable(stageRef);
  const { viewInfo } = useViewInfo();

  useStageContainerSize(stageRef);

  const wheelHandler = useWheelHandler(stageRef);
  const onDragMove = useDragMoveHandler();
  const { onMouseDown, onMouseMove, onMouseUp } = useMetaSelect(stageRef, onMetaDrag);

  const { x, y, scale } = viewInfo.viewport;
  const { width, height } = viewInfo.container;

  return (
    <Box sx={{ height: '100%', width: '100%' }} ref={ref}>
      <BaseCanvas
        ref={stageRef}
        x={-x * scale}
        y={-y * scale}
        width={width}
        height={height}
        scaleX={scale}
        scaleY={scale}
        draggable
        onWheel={wheelHandler}
        onDragMove={onDragMove}
        onMouseDown={onMouseDown}
        onMouseMove={onMouseMove}
        onMouseUp={onMouseUp}
      >
        {children}
      </BaseCanvas>
    </Box>
  );
};

export default Canvas;

function useStageContainerSize(stageRef: RefObject<Konva.Stage | null>) {
  const { setViewContainer } = useViewInfo();

  useLayoutEffect(() => {
    if(stageRef.current) {
      setViewContainer(stageRef.current.container().getBoundingClientRect());
    }
  }, [stageRef.current]);
 
  useResizeObserver(stageRef.current?.container() ?? null, (entry) => setViewContainer({ width: entry.contentRect.width, height: entry.contentRect.height }));
}

function useDragMoveHandler() {
  const { setContainerPosition } = usePosition();

  return useCallback((e: Konva.KonvaEventObject<DragEvent>) => {
    if(!(e.target instanceof Konva.Stage)) {
      return;
    }

    const stage = e.target;
    setContainerPosition({ x: -stage.x(), y: -stage.y() });
  }, [setContainerPosition]);
}

function useMetaSelect(stageRef: RefObject<Konva.Stage | null>, onMetaDrag: (e: MetaDragEvent) => void) {
  const convertCursorPosition = useCursorPositionConverter(stageRef);
  const [selecting, setSelecting] = useState(false);

  const fireMetaDrag = useCallback((e: Konva.KonvaEventObject<MouseEvent>, type: 'start' | 'move' | 'end') => {
    e.evt.preventDefault();

    const { x, y } = convertCursorPosition({ x: e.evt.clientX, y: e.evt.clientY });
    onMetaDrag({ type, position: { x, y }});
  }, [convertCursorPosition, onMetaDrag]);

  const onMouseDown = useCallback((e: Konva.KonvaEventObject<MouseEvent>) => {
    if (!(e.target instanceof Konva.Stage)) {
      return;
    }

    const metaPressed = e.evt.shiftKey || e.evt.ctrlKey || e.evt.metaKey;
    if (!metaPressed) {
      return;
    }

    setSelecting(true);
    stageRef.current?.draggable(false);
    fireMetaDrag(e, 'start');
  }, [setSelecting, fireMetaDrag]);

  const onMouseMove = useCallback((e: Konva.KonvaEventObject<MouseEvent>) => {
    if (selecting) {
      fireMetaDrag(e, 'move');
    }
  }, [selecting, fireMetaDrag]);


  const onMouseUp = useCallback((e: Konva.KonvaEventObject<DragEvent>) => {
    if (selecting) {
      setSelecting(false);
      stageRef.current?.draggable(true);
      fireMetaDrag(e, 'end');
    }
  }, [selecting, setSelecting, fireMetaDrag]);

  return { onMouseDown, onMouseMove, onMouseUp };
}

function useWheelHandler(stageRef: RefObject<Konva.Stage | null>) {
  const { wheelZoom } = useZoom();

  return useCallback((e: Konva.KonvaEventObject<WheelEvent>) => {
    e.evt.preventDefault();

    const pointer = stageRef.current?.getPointerPosition();
    if (pointer) {
      wheelZoom(pointer, e.evt.deltaY);
    }
  }, [stageRef.current, wheelZoom]);
}
