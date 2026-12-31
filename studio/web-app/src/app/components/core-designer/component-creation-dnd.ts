import { useCallback, useMemo, RefObject } from 'react';
import { useDrop, useDrag } from 'react-dnd';
import { useSelector } from 'react-redux';

import { useDndRef } from '../lib/use-dnd-ref';
import { Konva } from './drawing/konva';
import { useCursorPositionConverter } from './drawing/viewport-manips';
import { useCanvasTheme } from './drawing/theme';
import { Point } from './drawing/types';
import { AppState } from '../../store/types';
import { makeGetComponentDefinitionProperties } from '../../store/core-designer/selectors';
import { Component, ComponentDefinition, Position } from '../../store/core-designer/types';
import { computeComponentRect, lockSelectionPosition, posToGrid } from './drawing/shapes';

const ItemType = Symbol('dnd-canvas-create');

export function useDroppable(stageRef: RefObject<Konva.Stage | null>) {
  const convertCursorPosition = useCursorPositionConverter(stageRef);
  const [, drop] = useDrop({
    accept: ItemType,
    drop: (item, monitor) => {
      // the offset is always known during a drop
      return convertCursorPosition(monitor.getClientOffset()!);
    },
  });

  return useDndRef(drop);
}

export function useCreatable(definition: ComponentDefinition, onCreate: (position: Position) => void) {
  const newComponentPosition = useNewComponentPosition(definition);

  const [, drag] = useDrag({
    type: ItemType,
    end(item: unknown, monitor) {
      const point = monitor.getDropResult<Point>();
      if (!point) {
        return; // not dropped on the canvas
      }

      const newPosition = newComponentPosition(point);
      onCreate(newPosition);
    }
  });

  // TODO: improve preview

  return { ref: useDndRef(drag) };
}

function useNewComponentPosition(definition: ComponentDefinition) {
  const theme = useCanvasTheme();
  const getComponentDefinitionProperties = useMemo(() => makeGetComponentDefinitionProperties(), []);
  const properties = useSelector(useCallback((state: AppState) => getComponentDefinitionProperties(state, definition), [definition]));

  return useCallback((userPos: Point) => {
    // Create fake component to get its rect
    const fakeComponent: Component = {
      id: '',
      templateId: null,
      componentId: '',
      external: false,
      bindings: {},
      config: {}, 
      position: { x: 0, y: 0 },
      definition
    };

    const position = posToGrid(userPos);
    const rect = computeComponentRect(theme, fakeComponent, properties);
    const lockedPos = lockSelectionPosition(rect, position);

    return lockedPos;
  }, [theme, properties]);
}