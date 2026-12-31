import { FunctionComponent, memo, useCallback, useMemo } from 'react';

import { parseType } from '../../../lib/member-types';
import { useTabSelector } from '../../../lib/use-tab-selector';
import { useAddComponentToSelection, useToggleComponent } from '../../selection';
import { Konva, Rect } from '../../drawing/konva';
import { Point } from '../../drawing/types';
import { useCanvasTheme } from '../../drawing/theme';
import { useDrawnArea } from '../../drawing/view-info';
import { isRectInArea } from '../../drawing/viewport-manips';
import { computeComponentRect, posToGrid } from '../../drawing/shapes';
import { useSafeSelector } from '../../drawing/use-safe-selector';
import Border from '../../drawing/border';
import CulledGroup from '../../drawing/culled-group';
import HitRect from '../../drawing/hit-rect';
import { useMovableComponent, useComponentData } from '../../component-move';
import { isBindingTarget } from '../../binding-tools';
import { Title, Property, BorderGroup } from './layout';
import { BindingSource, DragEventType, useBindingDndSource, useBindingDraggable } from '../binding-dnd';

import { AppState } from '../../../../store/types';
import * as types from '../../../../store/core-designer/types';
import { getComponent, getPlugin, getInstance, makeGetComponentDefinitionProperties, getTemplate, getActiveTemplate } from '../../../../store/core-designer/selectors';
import { ComponentConfiguration, Template } from '../../../../store/core-designer/types';

export interface ComponentProps {
  componentId: string;
}

// Note: we split component layout and hit because the hit support the DnD which is not snapped to grid

export const SelectableComponent = memo<ComponentProps>(({ componentId }) => {
  const drawn = useIsDrawn(componentId);

  return drawn && (
    <>
      <ComponentLayout componentId={componentId} />
      <ComponentHit componentId={componentId} />
    </>
  );
});

export const SelectedComponent = memo<ComponentProps>(({ componentId }) => {
  const { position } = useComponentData(componentId);
  const { move, moveEnd } = useMovableComponent(componentId);
  const drawn = useIsDrawn(componentId, position);

  const dragMoveHandler = useCallback((e: Konva.KonvaEventObject<DragEvent>) => {
    const userPos: Point = { x: e.target.x(), y : e.target.y() };
    move(posToGrid(userPos));
  }, [move]);

  return (
    <>
      <ComponentSelectionMark
        componentId={componentId}
        position={position}
      />

      {drawn && (
        <>
          <ComponentLayout
            componentId={componentId}
            position={position}
          />

          <ComponentHit
            componentId={componentId}
            position={position}
            onDragMove={dragMoveHandler}
            onDragEnd={moveEnd}
          />
        </>
      )}
    </>
  );
});

function useIsDrawn(componentId: string, position?: types.Position) {
  const area = useDrawnArea();
  const rect = useComponentRect(componentId, position);
  return isRectInArea(area, rect);
}

function useComponentRect(componentId: string, position?: types.Position) {
  const theme = useCanvasTheme();
  const getComponentDefinitionProperties = useMemo(() => makeGetComponentDefinitionProperties(), []);
  const component = useSafeSelector(useCallback((state: AppState) => getComponent(state, componentId), [componentId]));
  const definition = useSafeSelector(useCallback((state: AppState) => getComponentDefinitionProperties(state, component.definition), [component.definition]));

  const movedComponent = { ...component, position: position || component.position };
  return computeComponentRect(theme, movedComponent, definition);
}

const ComponentSelectionMark: FunctionComponent<{componentId: string; position?: types.Position;}> = ({ componentId, position }) => {
  const theme = useCanvasTheme();
  const rect = useComponentRect(componentId, position);

  return (
    <Border
      {...rect}
      type='outer'
      color={theme.borderColorSelected}
      thickness={theme.selectionWidth}
    />
  );
};

interface ComponentLayoutProps {
  componentId: string;
  position?: types.Position;
}

// Memoized, as the check of the drawn area renders its parent
const ComponentLayout = memo<ComponentLayoutProps>(({ componentId, position }) => {
  const theme = useCanvasTheme();
  const getComponentDefinitionProperties = useMemo(() => makeGetComponentDefinitionProperties(), []);
  const component = useSafeSelector(useCallback((state: AppState) => getComponent(state, componentId), [componentId]));
  const properties = useSafeSelector(useCallback((state: AppState) => getComponentDefinitionProperties(state, component.definition), [component.definition]));
  const template = useTabSelector(getActiveTemplate);
  const bindingDndSource = useBindingDndSource();

  const stateItems = useMemo(() => buildMembers(template, componentId, properties, properties.stateIds), [template, componentId, properties]);
  const actionItems = useMemo(() => buildMembers(template, componentId, properties, properties.actionIds), [template, componentId, properties]);
  const configItems = useMemo(() => component.external ? [] : buildConfig(template, componentId, properties, component.config), [template, component.external, component.config, properties]);

  const movedComponent = { ...component, position: position || component.position };
  const rect = computeComponentRect(theme, movedComponent, properties);

  const yIndex = createIndexManager();
  yIndex.next(); // for title

  return (
    <>
      <CulledGroup {...rect} listening={false}>
        <Rect x={0} y={0} width={rect.width} height={rect.height} fill={component.external ? theme.backgroundColorExternal : theme.backgroundColor} />

        <Title text={component.componentId} />

        <DefinitionLayout yIndex={yIndex.add(2)} definition={component.definition} />

        <BorderGroup yIndex={yIndex.peek()}>
          {configItems.map((item, index) => (
            <Property
              key={index}
              yIndex={yIndex.next()}
              exported={item.exported}
              icon='config'
              primary={item.id}
              secondary={item.secondary}
              split='middle'
            />
          ))}
        </BorderGroup>

        <BorderGroup yIndex={yIndex.peek()}>
          {stateItems.map((item, index) => (
            <Property
              key={index}
              yIndex={yIndex.next()}
              highlight={!!bindingDndSource && isBindingTarget(bindingDndSource, item.bindingSource)}
              exported={item.exported}
              icon='state'
              primary={item.id}
              secondary={item.secondary}
              split='right'
              secondaryItalic
            />
          ))}
        </BorderGroup>

        <BorderGroup yIndex={yIndex.peek()}>
          {actionItems.map((item, index) => (
            <Property
              key={index}
              yIndex={yIndex.next()}
              highlight={!!bindingDndSource && isBindingTarget(bindingDndSource, item.bindingSource)}
              exported={item.exported}
              icon='action'
              primary={item.id}
              secondary={item.secondary}
              split='right'
              secondaryItalic
            />
          ))}
        </BorderGroup>

      </CulledGroup>
    </>
  );
});

const DefinitionLayout: FunctionComponent<{ definition: types.ComponentDefinition, yIndex: number; }> = ({ definition, yIndex }) => {
  switch (definition.type) {
    case 'plugin':
      return (
        <PluginLayout yIndex={yIndex} id={definition.id} />
      );

    case 'template':
      return (
        <TemplateLayout yIndex={yIndex} id={definition.id} />
      );
  }
};

const PluginLayout: FunctionComponent<{ id: string; yIndex: number; }> = ({ id, yIndex }) => {
  const plugin = useSafeSelector(useCallback((state: AppState) => getPlugin(state, id), [id]));
  const instance = useSafeSelector(useCallback((state: AppState) => getInstance(state, plugin.instance), [plugin.instance]));

  return (
    <BorderGroup yIndex={yIndex}>
      <Property yIndex={yIndex} icon='instance' primary={instance.instanceName} primaryItalic />
      <Property yIndex={yIndex + 1} icon='plugin' primary={`${plugin.module}.${plugin.name}`} primaryItalic />
    </BorderGroup>
  );
};

const TemplateLayout: FunctionComponent<{ id: string; yIndex: number; }> = ({ id, yIndex }) => {
  const template = useSafeSelector(useCallback((state: AppState) => getTemplate(state, id), [id]));

  return (
    <BorderGroup yIndex={yIndex}>
      <Property yIndex={yIndex} icon='template' primary={'<Templates>'} primaryItalic />
      <Property yIndex={yIndex + 1} icon='template' primary={template.templateId} primaryItalic />
    </BorderGroup>
  );
};

interface ComponentHitProps extends ComponentLayoutProps {
  onDragMove?: (e: Konva.KonvaEventObject<DragEvent>) => void;
  onDragEnd?: (e: Konva.KonvaEventObject<DragEvent>) => void;
}

const ComponentHit = memo<ComponentHitProps>(({ componentId, position, onDragMove, onDragEnd }) => {
  const theme = useCanvasTheme();
  const getComponentDefinitionProperties = useMemo(() => makeGetComponentDefinitionProperties(), []);
  const component = useSafeSelector(useCallback((state: AppState) => getComponent(state, componentId), [componentId]));
  const definition = useSafeSelector(useCallback((state: AppState) => getComponentDefinitionProperties(state, component.definition), [component.definition]));
  const template = useTabSelector(getActiveTemplate);
  const onDrag = useBindingDraggable();
  const selectComponent = useAddComponentToSelection();
  const toggleComponent = useToggleComponent();
  const select = useCallback(() => selectComponent(componentId), [selectComponent, componentId]);
  const toggle = useCallback(() => toggleComponent(componentId), [toggleComponent, componentId]);

  const stateItems = useMemo(() => buildMembers(template, componentId, definition, definition.stateIds), [template, componentId, definition]);
  const actionItems = useMemo(() => buildMembers(template, componentId, definition, definition.actionIds), [template, componentId, definition]);
  const configItemsCount = useMemo(() => component.external ? 0 : definition.configIds.length, [component.external, definition]);

  const mouseDownHandler = useCallback((e: Konva.KonvaEventObject<MouseEvent>) => {
    const metaPressed = e.evt.shiftKey || e.evt.ctrlKey || e.evt.metaKey;
    if (metaPressed) {
      toggle();
    } else {
      select();
    }
  }, [toggle, select]);

  const movedComponent = { ...component, position: position || component.position };
  const rect = computeComponentRect(theme, movedComponent, definition);

  const yIndex = createIndexManager();
  yIndex.add(configItemsCount + 3); // 3 => title + instance + plugin

  return (
    <CulledGroup
      {...rect}
      onMouseDown={mouseDownHandler}
      draggable={!!onDragMove && !!onDragEnd}
      onDragMove={onDragMove}
      onDragEnd={onDragEnd}
    >
      <HitRect width={rect.width} height={rect.height} />

      {stateItems.map((item, index) => (
        <PropertyHit
          key={index}
          onDrag={onDrag}
          bindingSource={item.bindingSource}
          yIndex={yIndex.next()}
        />
      ))}

      {actionItems.map((item, index) => (
        <PropertyHit
          key={index}
          onDrag={onDrag}
          bindingSource={item.bindingSource}
          yIndex={yIndex.next()}
        />
      ))}

    </CulledGroup>
  );
});

interface PropertyHitProps {
  yIndex: number;
  bindingSource: BindingSource;
  onDrag: (type: DragEventType, mousePosition: types.Position, source?: BindingSource) => void;
}

const PropertyHit: FunctionComponent<PropertyHitProps> = ({ yIndex, bindingSource, onDrag }) => {
  const theme = useCanvasTheme();
  const propertyOnDrag = useCallback((type: DragEventType, mousePosition: types.Position) => onDrag(type, mousePosition, bindingSource), [bindingSource, onDrag]);

  const yBase = theme.component.boxHeight * yIndex;

  const createDragEventHandler = (type: DragEventType) => {
    return (e: Konva.KonvaEventObject<DragEvent>) => {
      e.cancelBubble = true;
      propertyOnDrag(type, { x: e.evt.x, y: e.evt.y });
    };
  };

  const dragEndHandler = createDragEventHandler('end');

  return (
    <HitRect
      y={yBase}
      width={theme.component.width}
      height={theme.component.boxHeight}
      draggable
      onDragStart={createDragEventHandler('start')}
      onDragMove={createDragEventHandler('move')}
      onDragEnd={e => {
        e.target.position({ x: 0, y: yBase }); // only the mark follows the mouse, the click area stays on the property
        dragEndHandler(e);
      }}
    />
  );

}

function createIndexManager() {
  let index = 0;

  return { 
    next: () => index++,
    peek: () => index,
    add: (count: number) => {
      const actual = index;
      index += count;
      return actual;
    }
  };
}

function buildMembers(template: Template | undefined, componentId: string, properties: types.ComponentDefinitionProperties, ids: string[]) {
  return ids.map(id => {
    const exported = !!template && !!Object.values(template.exports.members).find(item => item.component === componentId && item.member === id);
    const member = properties.members[id];
    const bindingSource: BindingSource =  { componentId, memberName: id, memberType: member.memberType, valueType: member.valueType };
    return { id, exported, secondary: parseType(member.valueType).typeId, bindingSource };
  });
}

function buildConfig(template: Template | undefined, componentId: string, properties: types.ComponentDefinitionProperties, config: ComponentConfiguration | null) {
  return properties.configIds.map(id => {
    const exported = !!template && !!Object.values(template.exports.config).find(item => item.component === componentId && item.configName === id);
    const type = properties.config[id].valueType;
    const value = config?.[id];
    return { id, exported, secondary: renderConfigValue(type, value, exported) };
  });
}

function renderConfigValue(type: types.ConfigType, value: any, exported: boolean) {
  if (exported) {
    return '';
  } else if (value == null) {
    return '<missing>'
  } else {
    return value.toString();
  }
}
