import { FunctionComponent, useCallback } from 'react';

import Checkbox from '@mui/material/Checkbox';
import FormControlLabel from '@mui/material/FormControlLabel';
import Radio from '@mui/material/Radio';
import RadioGroup from '@mui/material/RadioGroup';
import IconButton from '@mui/material/IconButton';
import GetAppIcon from '@mui/icons-material/GetApp';

import { IconWithBadge } from '../lib/toolbar';
import CriteriaBar from '../lib/criteria-bar';
import DebouncedTextField from '../lib/debounced-text-field';
import LevelSelector from './level-selector';

export type CriteriaDisplay = 'console' | 'table';

export interface CriteriaDefinition {
  name: string | null;
  instance: string | null;
  message: string | null;
  error: boolean | null;
  levelMin: number | null;
  levelMax: number | null;
  display: CriteriaDisplay;
}

type SetCriteria = (updater: (prevState: CriteriaDefinition) => CriteriaDefinition) => void;

interface CriteriaProps {
  criteria: CriteriaDefinition;
  setCriteria: SetCriteria;
  onDownload: (type: 'csv' | 'jsonl') => void;
}

const Criteria: FunctionComponent<CriteriaProps> = ({ criteria, setCriteria, onDownload }) => {
  const [name, setName] = useTextValue(criteria, setCriteria, 'name');
  const [instance, setInstance] = useTextValue(criteria, setCriteria, 'instance');
  const [message, setMessage] = useTextValue(criteria, setCriteria, 'message');
  const [errorChecked, errorIndeterminate, changeError] = useCheckboxValue(criteria, setCriteria, 'error');
  const [levelMin, setMinLevel] = useLevelMinValue(criteria, setCriteria);
  const [levelMax, setMaxLevel] = useLevelMaxValue(criteria, setCriteria);
  const [display, setDisplay] = useDisplayValue(criteria, setCriteria);

  return (
    <CriteriaBar>
      <IconButton onClick={() => onDownload('csv')}>
        <IconWithBadge
          main={<GetAppIcon />}
          badge={<span>CSV</span>}
        />
      </IconButton>

      <IconButton onClick={() => onDownload('jsonl')}>
        <IconWithBadge
          main={<GetAppIcon />}
          badge={<span>JSONL</span>}
        />
      </IconButton>

      <DebouncedTextField label='Nom' sx={{ width: '50ch' }} value={name} onChange={setName} />
      <DebouncedTextField label='Instance' sx={{ width: '25ch' }} value={instance} onChange={setInstance} />
      <DebouncedTextField label='Message' sx={{ width: '50ch' }} value={message} onChange={setMessage} />
      <LevelSelector label='Niveau min' sx={{ width: '12ch' }} value={levelMin} onChange={setMinLevel} />
      <LevelSelector label='Niveau max' sx={{ width: '12ch' }} value={levelMax} onChange={setMaxLevel} />
      <FormControlLabel label='Contient une erreur' control={<Checkbox color='primary' checked={errorChecked} indeterminate={errorIndeterminate} onChange={changeError}/>} />

      <RadioGroup row value={display} onChange={event => setDisplay(event.target.value as CriteriaDisplay)}>
        <FormControlLabel value="console" control={<Radio color="primary" />} label="Console" />
        <FormControlLabel value="table" control={<Radio color="primary" />} label="Table" />
      </RadioGroup>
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

function useCheckboxValue(criteria: CriteriaDefinition, setCriteria: SetCriteria, key: 'error'): [boolean, boolean, () => void] {
  const changeValue = useCallback(() => setCriteria(prevState => ({ ...prevState, [key]: getTriStateNext(prevState[key]) })), [setCriteria, key]);
  const value = criteria[key];
  const checked = value === true;
  const indeterminate = value === null;
  return [checked, indeterminate, changeValue];
}

function getTriStateNext(value: boolean | null) {
  switch(value) {
    case null:
      return true;
    case true:
      return false;
    case false:
      return null;
  }
}

function useLevelMinValue(criteria: CriteriaDefinition, setCriteria: SetCriteria): [number | null, (newValue: number | null) => void] {
  const setValue = useCallback((levelMin: number | null) => {
    setCriteria(prevState => ({ ...prevState, levelMin, levelMax: computeNewMax(prevState.levelMax, levelMin) }));
  }, [setCriteria]);
  return [criteria.levelMin, setValue];
}

function useLevelMaxValue(criteria: CriteriaDefinition, setCriteria: SetCriteria): [number | null, (newValue: number | null) => void] {
  const setValue = useCallback((levelMax: number | null) => {
    setCriteria(prevState => ({ ...prevState, levelMin: computeNewMin(prevState.levelMin, levelMax), levelMax }));
  }, [setCriteria]);
  return [criteria.levelMax, setValue];
}

function computeNewMax(prevMax: number | null, newMin: number | null) {
  return prevMax === null || newMin === null || prevMax >= newMin ? prevMax : newMin;
}

function computeNewMin(prevMin: number | null, newMax: number | null) {
  return prevMin === null || newMax === null || prevMin <= newMax ? prevMin : newMax;
}

function useDisplayValue(criteria: CriteriaDefinition, setCriteria: SetCriteria): [CriteriaDisplay, (newValue: CriteriaDisplay) => void] {
  const changeValue = useCallback((newValue: CriteriaDisplay) => {
    setCriteria(prevState => ({ ...prevState, display: newValue }));
  }, [setCriteria]);

  return [criteria.display, changeValue];
}
