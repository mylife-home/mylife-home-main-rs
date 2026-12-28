import { useDispatch } from 'react-redux';
import { AppDispatch } from '../../store/types';

/**
 * Dispatch actions and thunks. Dispatching a thunk gives what it returns.
 */
export const useAppDispatch = () => useDispatch<AppDispatch>();
