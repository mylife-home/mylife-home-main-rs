import { FunctionComponent, useCallback, useMemo } from 'react';
import { useSelector } from 'react-redux';

import { useTabPanelId } from '../../lib/tab-panel';
import { Rect } from '../drawing/konva';
import { useCanvasTheme } from '../drawing/theme';
import { computeComponentRect } from '../drawing/shapes';
import { useSafeSelector } from '../drawing/use-safe-selector';
import { useComponentData } from '../component-move';
import { AppState } from '../../../store/types';
import { getComponent, isComponentSelected, makeGetComponentDefinitionProperties } from '../../../store/core-designer/selectors';

export interface ComponentProps {
  componentId: string;
}

const Component: FunctionComponent<ComponentProps> = ({ componentId }) => {
  const tabId = useTabPanelId();
  const selected = useSelector(useCallback((state: AppState) => isComponentSelected(state, tabId, componentId), [tabId, componentId]));

  return selected ? (
    <SelectedComponent componentId={componentId} />
  ) : (
    <SelectableComponent componentId={componentId} />
  );
};

export default Component;

// Follows the component while it is dragged
const SelectedComponent: FunctionComponent<ComponentProps> = ({ componentId }) => {
  const theme = useCanvasTheme();
  const { component, definition } = useComponentData(componentId);
  const rect = computeComponentRect(theme, component, definition);

  return (
    <Rect {...rect} fill={theme.borderColorSelected} />
  );
};

const SelectableComponent: FunctionComponent<ComponentProps> = ({ componentId }) => {
  const theme = useCanvasTheme();
  const getComponentDefinitionProperties = useMemo(() => makeGetComponentDefinitionProperties(), []);
  const component = useSafeSelector(useCallback((state: AppState) => getComponent(state, componentId), [componentId]));
  const definition = useSafeSelector(useCallback((state: AppState) => getComponentDefinitionProperties(state, component.definition), [component.definition]));
  const rect = computeComponentRect(theme, component, definition);

  return (
    <Rect {...rect} fill={component.external ? theme.borderColorExternal : theme.borderColor} />
  );
};
