import { useMemo, useCallback } from 'react';
import { useAppDispatch } from '../lib/use-app-dispatch';
import { useTabPanelId } from '../lib/tab-panel';

import { Selection, BindingSelection, MultiSelectionIds, ComponentsSelection } from '../../store/core-designer/types';
import { select, toggleComponentSelection, selectComponent } from '../../store/core-designer/slice';

// Used by each item of the canvas: does not read the selection, else they would all render on each change
function useSelectionActions() {
  const tabId = useTabPanelId();
  const dispatch = useAppDispatch();

  return useMemo(() => ({
    select: (selection: Selection) => dispatch(select({ tabId, selection })),
    selectComponent: (componentId: string) => dispatch(selectComponent({ tabId, componentId })),
    toggleComponentSelection: (componentId: string) => dispatch(toggleComponentSelection({ tabId, componentId })),
  }), [tabId, dispatch]);
}

export function useAddComponentToSelection() {
  const { selectComponent } = useSelectionActions();
  return selectComponent;
}

export function useSelectComponent() {
  const { select } = useSelectionActions();

  return useCallback((componentId: string) => {
    const newSelection: ComponentsSelection = { type: 'components', ids: { [componentId]: true } };
    select(newSelection);
  }, [select]);
}

export function useToggleComponent() {
  const { toggleComponentSelection } = useSelectionActions();
  return toggleComponentSelection;
}

export function useSelectComponents() {
  const { select } = useSelectionActions();

  return useCallback((componentsIds: string[]) => {
    const ids: MultiSelectionIds = {};
    for (const id of componentsIds) {
      ids[id] = true;
    }

    const newSelection: ComponentsSelection = { type: 'components', ids };
    select(newSelection);
  }, [select]);
}

export function useSelectBinding() {
  const { select } = useSelectionActions();

  return useCallback((bindingId: string) => {
    const newSelection: BindingSelection = { type: 'binding', id: bindingId };
    select(newSelection);
  }, [select]);
}
