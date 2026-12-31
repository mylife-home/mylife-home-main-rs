import { FunctionComponent, useCallback, useEffect, useState, useMemo } from 'react';
import { styled } from '@mui/material/styles';
import Button from '@mui/material/Button';
import ButtonGroup from '@mui/material/ButtonGroup';
import IconButton from '@mui/material/IconButton';
import FlashOnIcon from '@mui/icons-material/FlashOn';
import Tooltip from '@mui/material/Tooltip';
import TextField from '@mui/material/TextField';
import Select from '@mui/material/Select';
import MenuItem from '@mui/material/MenuItem';

import { executeComponentAction } from '../../../store/online-components-view/slice';
import { useReportError } from '../../lib/use-error-handling';
import { useAppDispatch } from '../../lib/use-app-dispatch';
import { parseType, Type, Range, Enum } from '../../lib/member-types';

// An editor and the button which executes the action
const EditorRoot = styled('div')(({ theme }) => ({
  display: 'flex',
  alignItems: 'center',

  '& > :not(button)': {
    width: 110,
    margin: 0,
  },

  '& > .datetime': {
    width: 170,
  },

  '& > button': {
    padding: theme.spacing(1),
  },
}));

// A button for each value, a click executes the action
const ChoicesRoot = styled(ButtonGroup)(({ theme }) => ({
  flexWrap: 'wrap',

  '& .MuiButton-root': {
    minWidth: 0,
    padding: theme.spacing(0, 2),
    textTransform: 'none',
  },
}));

const MAX_CHOICES = 6; // an enum with more values is a list

const ExecuteComponentAction: FunctionComponent<{ componentId: string; action: string; valueType: string }> = ({ componentId, action, valueType }) => {
  const execute = useActionConnect(componentId, action);
  const type = useMemo(() => parseType(valueType), [valueType]);
  const uniqueId = `${componentId}.${action}`;

  switch (type.typeId) {
    case 'bool':
      return <Choices values={[true, false]} onExecute={execute} />;

    case 'range':
      return <RangeEditor uniqueId={uniqueId} type={type} onExecute={execute} />;

    case 'float':
      return <FloatEditor uniqueId={uniqueId} type={type} onExecute={execute} />;

    case 'text':
      return <TextEditor uniqueId={uniqueId} type={type} onExecute={execute} />;

    case 'datetime':
      return <DatetimeEditor uniqueId={uniqueId} type={type} onExecute={execute} />;

    case 'enum': {
      const { values } = type as Enum;
      return values.length <= MAX_CHOICES ? (
        <Choices values={values} onExecute={execute} />
      ) : (
        <EnumEditor uniqueId={uniqueId} type={type} onExecute={execute} />
      );
    }

    default:
      // Unhandled case, no execution possible => do not show anything.
      return null;
  }
};

export default ExecuteComponentAction;

function useActionConnect(componentId: string, action: string) {
  const dispatch = useAppDispatch();
  return useCallback((value: any) => dispatch(executeComponentAction({ componentId, action, value })), [dispatch, componentId, action]);
}

interface EditorProps {
  uniqueId: string; // Identifier to know when the component is showing a different control (and reset its state)
  type: Type;
  onExecute: (value: any) => void;
}

const ExecuteButton: FunctionComponent<{ onClick: () => void }> = ({ onClick }) => (
  <Tooltip title="Executer l'action sur le composant">
    <IconButton onClick={onClick}>
      <FlashOnIcon fontSize="small" />
    </IconButton>
  </Tooltip>
);

const Choices: FunctionComponent<{ values: (string | boolean)[]; onExecute: (value: any) => void }> = ({ values, onExecute }) => (
  <ChoicesRoot size="small">
    {values.map(value => (
      <Button key={`${value}`} onClick={() => onExecute(value)}>{`${value}`}</Button>
    ))}
  </ChoicesRoot>
);

const RangeEditor: FunctionComponent<EditorProps> = ({ uniqueId, type, onExecute }) => {
  const onError = useReportError();
  const [value, setValue] = useState('');
  useEffect(() => setValue(''), [uniqueId]);
  const range = type as Range;

  const execute = () => {
    const rangeValue = Number.parseInt(value, 10);
    try {
      if (isNaN(rangeValue) || rangeValue < range.min || rangeValue > range.max) {
        throw new Error('Range invalide.');
      }
    } catch (err) {
      onError(err);
      return;
    }

    onExecute(rangeValue);
  };

  return (
    <EditorRoot>
      <TextField value={value} onChange={(e) => setValue(e.target.value)} type="number" slotProps={{ htmlInput: { step: 1, min: range.min, max: range.max } }} />
      <ExecuteButton onClick={execute} />
    </EditorRoot>
  );
};

const FloatEditor: FunctionComponent<EditorProps> = ({ uniqueId, onExecute }) => {
  const onError = useReportError();
  const [value, setValue] = useState('');
  useEffect(() => setValue(''), [uniqueId]);

  const execute = () => {
    const floatValue = Number.parseFloat(value);
    try {
      if (isNaN(floatValue)) {
        throw new Error('Nombre invalide.');
      }
    } catch (err) {
      onError(err);
      return;
    }

    onExecute(floatValue);
  };

  return (
    <EditorRoot>
      <TextField value={value} onChange={(e) => setValue(e.target.value)} type="number" />
      <ExecuteButton onClick={execute} />
    </EditorRoot>
  );
};

const TextEditor: FunctionComponent<EditorProps> = ({ uniqueId, onExecute }) => {
  const [value, setValue] = useState('');
  useEffect(() => setValue(''), [uniqueId]);

  return (
    <EditorRoot>
      <TextField value={value} onChange={(e) => setValue(e.target.value)} type="text" />
      <ExecuteButton onClick={() => onExecute(value)} />
    </EditorRoot>
  );
};

// The input works in local time; the action carries milliseconds since the epoch.
const DatetimeEditor: FunctionComponent<EditorProps> = ({ uniqueId, onExecute }) => {
  const onError = useReportError();
  const [value, setValue] = useState('');
  useEffect(() => setValue(''), [uniqueId]);

  const execute = () => {
    const timestamp = new Date(value).getTime();

    if (isNaN(timestamp)) {
      onError(new Error('Date invalide.'));
      return;
    }

    onExecute(timestamp);
  };

  return (
    <EditorRoot>
      <TextField value={value} onChange={(e) => setValue(e.target.value)} type="datetime-local" className="datetime" />
      <ExecuteButton onClick={execute} />
    </EditorRoot>
  );
};

const EnumEditor: FunctionComponent<EditorProps> = ({ uniqueId, type, onExecute }) => {
  const onError = useReportError();
  const [value, setValue] = useState('');
  useEffect(() => setValue(''), [uniqueId]);
  const enumType = type as Enum;

  const execute = () => {
    try {
      if(!enumType.values.includes(value)) {
        throw new Error('Valeur invalide.');
      }
    } catch (err) {
      onError(err);
      return;
    }

    onExecute(value);
  };

  return (
    <EditorRoot>
      <Select value={value} onChange={(e) => setValue(e.target.value)}>
        {enumType.values.map((value) => (
          <MenuItem key={value} value={value}>{value}</MenuItem>
        ))}
      </Select>
      <ExecuteButton onClick={execute} />
    </EditorRoot>
  );
};
