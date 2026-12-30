import { FunctionComponent, useCallback } from 'react';
            
import CriteriaBar from '../lib/criteria-bar';
import DebouncedTextField from '../lib/debounced-text-field';
import { CriteriaDefinition, HistoryItemType } from '../../store/online-history/types';
import TypesSelector from './types-selector';

type SetCriteria = (updater: (prevState: CriteriaDefinition) => CriteriaDefinition) => void;

interface CriteriaProps {
  criteria: CriteriaDefinition;
  setCriteria: SetCriteria;
}

const Criteria: FunctionComponent<CriteriaProps> = ({ criteria, setCriteria }) => {
  const [types, setTypes] = useTypesValue(criteria, setCriteria);
  const [instance, setInstance] = useTextValue(criteria, setCriteria, 'instance');
  const [component, setComponent] = useTextValue(criteria, setCriteria, 'component');
  const [state, setState] = useTextValue(criteria, setCriteria, 'state');

  return (
    <CriteriaBar>
      <TypesSelector value={types} onChange={setTypes} />
      <DebouncedTextField label='Instance' sx={{ width: '25ch' }} value={instance} onChange={setInstance} />
      <DebouncedTextField label='Component' sx={{ width: '50ch' }} value={component} onChange={setComponent} />
      <DebouncedTextField label='État' sx={{ width: '50ch' }} value={state} onChange={setState} />
    </CriteriaBar>
  );
};

export default Criteria;

function useTextValue(criteria: CriteriaDefinition, setCriteria: SetCriteria, key: keyof CriteriaDefinition): [string, (newValue: string) => void] {
  const changeValue = useCallback((newValue: string) => {
    setCriteria(prevState => ({ ...prevState, [key]: newValue || null }));
  }, [setCriteria, key]);

  const value = criteria[key] as string || '';

  return [value, changeValue];
}

function useTypesValue(criteria: CriteriaDefinition, setCriteria: SetCriteria): [HistoryItemType[] | null, (newValue: HistoryItemType[] | null) => void] {
  const changeValue = useCallback((newValue: HistoryItemType[] | null) => {
    setCriteria(prevState => ({ ...prevState, types: newValue }));
  }, [setCriteria]);

  const value = criteria.types;

  return [value, changeValue];
}
