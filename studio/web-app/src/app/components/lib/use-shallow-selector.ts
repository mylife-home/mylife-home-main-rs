import { shallowEqual, useSelector } from 'react-redux';
import { AppState } from '../../store/types';

// For the selectors building a new object on each call: its content is compared, else each change of the store renders again
export function useShallowSelector<TValue>(selector: (state: AppState, id: string) => TValue, id: string) {
  return useSelector<AppState, TValue>(state => selector(state, id), shallowEqual);
}
