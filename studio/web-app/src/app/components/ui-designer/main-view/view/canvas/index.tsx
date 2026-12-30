import React, { FunctionComponent, PropsWithChildren } from 'react';
import Box from '@mui/material/Box';

import AutoSizer from '../../../../lib/auto-sizer';
import { useViewState, useControlState, useTemplateInstanceState } from '../view-state';
import { useDroppable } from './dnd';
import { CanvasContainerContextProvider, CanvasContainer } from './container';
import DragLayer from './drag-layer';
import CanvasItem from './item';
import { CanvasViewView, CanvasControlView, CanvasTemplateInstanceView } from './view';

const Canvas: FunctionComponent = () => {
  const { view } = useViewState();

  return (
    <CanvasContainerContextProvider>
      <AutoSizer>
        {({ height, width }) => (
          <DropContainer style={{ height, width }}>
            <CanvasContainer>

              <CanvasWindow />

              {view.templates.map(id => (
                <CanvasTemplateInstance key={id} id={id} />
              ))}

              {view.controls.map(id => (
                <CanvasControl key={id} id={id} />
              ))}

            </CanvasContainer>
          </DropContainer>
        )}
      </AutoSizer>
  
      <DragLayer />
    </CanvasContainerContextProvider>
  );
};

export default Canvas;

const DropContainer: FunctionComponent<PropsWithChildren<{ style?: React.CSSProperties }>> = ({ style, children }) => {
  // need to access useDroppable inner CanvasContainerContextProvider
  const drop = useDroppable();

  return (
    <Box sx={{ overflow: 'auto' }} style={style} ref={drop}>
      {children}
    </Box>
  );
}

const CanvasWindow: FunctionComponent = () => {
  const { view, resize, selected, select } = useViewState();

  return (
    <CanvasItem size={{ width: view.width, height: view.height }} onResize={(size) => resize(size)} selected={selected} onSelect={select}>
      <CanvasViewView />
    </CanvasItem>
  );
};

const CanvasControl: FunctionComponent<{ id: string }> = ({ id }) => {
  const { control, update, selected, select } = useControlState(id);

  return (
    <CanvasItem
      type='control'
      id={id}
      size={{ width: control.width, height: control.height }}
      position={{ x: control.x, y: control.y }}
      selected={selected}
      onResize={(size) => update(size)}
      onMove={(position) => update(position)}
      onSelect={select}
    >
      <CanvasControlView id={id} />
    </CanvasItem>
  );
};

const CanvasTemplateInstance: FunctionComponent<{ id: string }> = ({ id }) => {
  const { templateInstance, template, move, selected, select } = useTemplateInstanceState(id);

  return (
    <CanvasItem
      type='template-instance'
      id={id}
      size={{ width: template.width, height: template.height }}
      position={{ x: templateInstance.x, y: templateInstance.y }}
      selected={selected}
      onMove={(position) => move(position.x, position.y)}
      onSelect={select}
    >
      <CanvasTemplateInstanceView id={id} />
    </CanvasItem>
  );
};
