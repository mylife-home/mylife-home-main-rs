import { FunctionComponent, PropsWithChildren, RefObject, createContext, useState, useMemo, useContext, useCallback } from 'react';
import * as types from '../../../store/core-designer/types';
import { Konva } from '../drawing/konva';
import { useCursorPositionConverter } from '../drawing/viewport-manips';

export interface BindingSource {
  componentId: string;
  memberName: string;

  // Info below are not mandatory but this avoid multiple store accesses
  memberType: types.MemberType;
  valueType: string;
};

export interface BindingDnd {
  source: BindingSource;
  mousePosition: types.Position;
}

export type DragEventType = 'start' | 'move' | 'end';

interface BindingDndProps {
  source: BindingSource | null; // null if not dragging
  // Source only used when event = start
  onDrag: (type: DragEventType, mousePosition: types.Position, source?: BindingSource) => void;
}

export const BindingDndContext = createContext<BindingDndProps>(null!); // always read under a provider

// Apart, as it changes on each mouse move and only the mark reads it
const BindingDndInfoContext = createContext<BindingDnd | null>(null);

function useBindingDnd() {
  return useContext(BindingDndContext);
}

export function useBindingDraggable() {
  const { onDrag } = useBindingDnd();
  return onDrag;
}

export function useBindingDndSource() {
  const { source } = useBindingDnd();
  return source;
}

export function useBindingDndInfo() {
  return useContext(BindingDndInfoContext);
}

export const BindingDndProvider: FunctionComponent<PropsWithChildren<{ stageRef: RefObject<Konva.Stage | null>, onDrop: (source: BindingSource, mousePosition: types.Position) => void }>> = ({ children, stageRef, onDrop }) => {
  const [value, setValue] = useState<BindingDnd | null>(null);
  const convertCursorPosition = useCursorPositionConverter(stageRef);
  
  const onDrag = useCallback((type: DragEventType, mousePosition: types.Position, source?: BindingSource) => setValue(actualValue => {
    switch(type) {
      case 'start':
        if(!source) {
          throw new Error('source mandatory on start');
        }
        
        return { mousePosition: convertCursorPosition(mousePosition), source };
      case 'move':
        return actualValue && { ...actualValue, mousePosition: convertCursorPosition(mousePosition) };

      case 'end':
        if (actualValue) {
          onDrop(actualValue.source, convertCursorPosition(mousePosition));
        }
        return null;

      default:
        throw new Error(`Unknown event type: '${type}'`);
    }
  }), [setValue, onDrop, convertCursorPosition]);

  const source = value && value.source;
  const contextProps = useMemo(() => ({ source, onDrag }), [source, onDrag]);

  return (
    <BindingDndContext.Provider value={contextProps}>
      <BindingDndInfoContext.Provider value={value}>
        {children}
      </BindingDndInfoContext.Provider>
    </BindingDndContext.Provider>
  );
}
