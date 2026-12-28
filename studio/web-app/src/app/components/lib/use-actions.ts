import { ActionCreatorsMapObject, ActionCreator, bindActionCreators } from 'redux';
import { useMemo } from 'react';
import { useAppDispatch } from './use-app-dispatch';

export function useAction<A, C extends ActionCreator<A>>(action: C): C {
  const dispatch = useAppDispatch();
  return useMemo(
    () => bindActionCreators(action, dispatch),
    [dispatch]
  );
}

export function useActions<A, M extends ActionCreatorsMapObject<A>>(actions: M): M {
  const dispatch = useAppDispatch();
  return useMemo(
    () => bindActionCreators(actions, dispatch),
    [dispatch]
  );
}
