import { FunctionComponent, memo, useMemo, useCallback } from 'react';
import { useSelector } from 'react-redux';

import { useTabPanelId } from '../../lib/tab-panel';
import { useSelectBinding } from '../selection';
import { Arrow } from '../drawing/konva';
import { GRID_STEP_SIZE } from '../drawing/defs';
import { useCanvasTheme } from '../drawing/theme';
import { computeBindingAnchors } from '../drawing/shapes';
import { Point } from '../drawing/types';
import { useSafeSelector } from '../drawing/use-safe-selector';
import { useDrawnArea } from '../drawing/view-info';
import { isLineInArea } from '../drawing/viewport-manips';
import { useComponentData } from '../component-move';

import { AppState } from '../../../store/types';
import * as types from '../../../store/core-designer/types';
import { getBinding, getComponent, isBindingSelected, makeGetComponentDefinitionProperties } from '../../../store/core-designer/selectors';

export interface BindingProps {
  bindingId: string;
}

/** Follows its components while they are dragged */
export const MovableBinding = memo<BindingProps>(({ bindingId }) => {
  const binding = useSafeSelector(useCallback((state: AppState) => getBinding(state, bindingId), [bindingId]));
  const { component: sourceComponent, definition: sourceDefinition } = useComponentData(binding.sourceComponent);
  const { component: targetComponent, definition: targetDefinition } = useComponentData(binding.targetComponent);

  const { sourceAnchor, targetAnchor } = useAnchors(binding, sourceComponent, sourceDefinition, targetComponent, targetDefinition);

  return (
    <BindingLayout bindingId={bindingId} sourceAnchor={sourceAnchor} targetAnchor={targetAnchor} />
  );
});

export const FixedBinding = memo<BindingProps>(({ bindingId }) => {
  const binding = useSafeSelector(useCallback((state: AppState) => getBinding(state, bindingId), [bindingId]));
  const getSourceComponentDefinitionProperties = useMemo(() => makeGetComponentDefinitionProperties(), []);
  const sourceComponent = useSafeSelector(useCallback((state: AppState) => getComponent(state, binding.sourceComponent), [binding.sourceComponent]));
  const sourceDefinition = useSafeSelector(useCallback((state: AppState) => getSourceComponentDefinitionProperties(state, sourceComponent.definition), [sourceComponent.definition]));
  const getTargetComponentDefinitionProperties = useMemo(() => makeGetComponentDefinitionProperties(), []);
  const targetComponent = useSafeSelector(useCallback((state: AppState) => getComponent(state, binding.targetComponent), [binding.targetComponent]));
  const targetDefinition = useSafeSelector(useCallback((state: AppState) => getTargetComponentDefinitionProperties(state, targetComponent.definition), [targetComponent.definition]));

  const { sourceAnchor, targetAnchor } = useAnchors(binding, sourceComponent, sourceDefinition, targetComponent, targetDefinition);

  return (
    <BindingLayout bindingId={bindingId} sourceAnchor={sourceAnchor} targetAnchor={targetAnchor} />
  );
});

const BindingLayout: FunctionComponent<{ bindingId: string; sourceAnchor: Point; targetAnchor: Point; }> = ({ bindingId, sourceAnchor, targetAnchor }) => {
  const theme = useCanvasTheme();
  const tabId = useTabPanelId();
  const area = useDrawnArea();
  const selected = useSelector(useCallback((state: AppState) => isBindingSelected(state, tabId, bindingId), [tabId, bindingId]));
  const selectBinding = useSelectBinding();
  const select = useCallback(() => selectBinding(bindingId), [selectBinding, bindingId]);
  const points = useMemo(() => [sourceAnchor.x, sourceAnchor.y, targetAnchor.x, targetAnchor.y], [sourceAnchor.x, sourceAnchor.y, targetAnchor.x, targetAnchor.y]);

  if (!isLineInArea(area, sourceAnchor, targetAnchor)) {
    return null;
  }

  const color = selected ? theme.borderColorSelected : theme.color;

  return (
    <Arrow
      fill={color}
      stroke={color}
      points={points}
      onMouseDown={select}
      pointerLength={theme.binding.pointerLength}
      pointerWidth={theme.binding.pointerWidth}
      strokeWidth={theme.binding.strokeWidth}
      hitStrokeWidth={GRID_STEP_SIZE}
    />
  );
};

function useAnchors(binding: types.Binding, sourceComponent: types.Component, sourceDefinition: types.ComponentDefinitionProperties, targetComponent: types.Component, targetDefinition: types.ComponentDefinitionProperties) {
  const theme = useCanvasTheme();

  return useMemo(
    () => computeBindingAnchors(theme, binding, sourceComponent, sourceDefinition, targetComponent, targetDefinition),
    [
      theme,
      sourceComponent.position.x,
      sourceComponent.position.y,
      targetComponent.position.x,
      targetComponent.position.y,
      sourceComponent.id,
      targetComponent.id,
      binding.sourceState,
      binding.targetAction
    ]
  );
}
