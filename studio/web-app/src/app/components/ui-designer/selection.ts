import { useCallback } from 'react';
import { useSelector } from 'react-redux';
import { useAppDispatch } from '../lib/use-app-dispatch';
import { useTabPanelId } from '../lib/tab-panel';

import { AppState } from '../../store/types';
import { Selection } from '../../store/ui-designer/types';
import { getSelection } from '../../store/ui-designer/selectors';
import { select } from '../../store/ui-designer/actions';

export function useSelection() {
  const tabId = useTabPanelId();
  const dispatch = useAppDispatch();

  return {
    selection: useSelector((state: AppState) => getSelection(state, tabId)),
    select: useCallback((selection: Selection) => {
      dispatch(select({ tabId, selection }));
    }, [tabId, dispatch])
  };
}
