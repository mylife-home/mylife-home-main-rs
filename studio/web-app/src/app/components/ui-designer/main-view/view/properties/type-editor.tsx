import { FunctionComponent, useMemo } from 'react';
import { styled } from '@mui/material/styles';
import TextField from '@mui/material/TextField';
import Box from '@mui/material/Box';
import Checkbox from '@mui/material/Checkbox';
import FormControlLabel from '@mui/material/FormControlLabel';
import Select from '@mui/material/Select';
import MenuItem from '@mui/material/MenuItem';
import Slider from '@mui/material/Slider';

import { ControlDisplayMapItem } from '../../../../../api/ui-model';
import StringEditor from '../../common/string-editor';
import { parseType, Range, Enum } from '../../../../lib/member-types';

const Editors = styled('div')(({ theme }) => ({
  flex: 1,
  display: 'flex',
  flexDirection: 'row',
  alignItems: 'center',

  '&& > *': {
    flex: 1,
    marginLeft: theme.spacing(1),
    marginRight: theme.spacing(1),
  },
}));


interface ItemProps {
  item: ControlDisplayMapItem;
  onChange: (props: Partial<ControlDisplayMapItem>) => void;
}

export interface TypeEditorProps extends ItemProps {
  valueType: string | undefined;
}

const TypeEditor: FunctionComponent<TypeEditorProps> = ({ valueType, ...itemProps }) => {
  const type = useType(valueType);

  if (!type) {
    return <Unhandled reason="Sélectionner un composant" />;
  }

  switch (type.typeId) {
    case 'range': {
      const rangeType = type as Range;
      return <RangeEditor min={rangeType.min} max={rangeType.max} {...itemProps} />;
    }

    case 'text':
      return <TextEditor {...itemProps} />;

    case 'float':
      return <FloatEditor {...itemProps} />;

    case 'bool':
      return <BoolEditor {...itemProps} />;

    case 'enum': {
      const enumType = type as Enum;
      return <EnumEditor options={enumType.values} {...itemProps} />;
    }

    // 'datetime' has no editor here, so it lands in the default branch.
    default:
      return <Unhandled reason={`Non supporté : ${type.typeId}`} />;
  }
};

export default TypeEditor;

function useType(value: string | undefined) {
  return useMemo(() => (value ? parseType(value) : null), [value]);
}

const Unhandled: FunctionComponent<{ reason: string }> = ({ reason }) => {
  return (
    <Box sx={{ flex: 1, fontStyle: 'italic' }}>
      ({reason})
    </Box>
  );
};

const RangeEditor: FunctionComponent<ItemProps & { min: number; max: number }> = ({ item, onChange, min, max }) => {
  const onSliderChange = (event: Event, newValue: number[]) => {
    const [min, max] = newValue;
    onChange({ min, max });
  };

  return (
    <Editors>
      <TextField label="min" value={format(item.min)} onChange={(e) => onChange({ min: parse(e.target.value, 'int') })} type="number" slotProps={{ htmlInput: { min, max } }} />
      <TextField label="max" value={format(item.max)} onChange={(e) => onChange({ max: parse(e.target.value, 'int') })} type="number" slotProps={{ htmlInput: { min, max } }} />
      <Slider min={min} max={max} value={[item.min ?? min, item.max ?? min]} onChange={onSliderChange} />
    </Editors>
  );
};

const TextEditor: FunctionComponent<ItemProps> = ({ item, onChange }) => {
  return <StringEditor value={item.value as string} onChange={value => onChange({ value })} />;
};

const FloatEditor: FunctionComponent<ItemProps> = ({ item, onChange }) => {
  return (
    <Editors>
      <TextField label="min" value={format(item.min)} onChange={(e) => onChange({ min: parse(e.target.value, 'float') })} type="number" />
      <TextField label="max" value={format(item.max)} onChange={(e) => onChange({ max: parse(e.target.value, 'float') })} type="number" />
    </Editors>
  );
};

const BoolEditor: FunctionComponent<ItemProps> = ({ item, onChange }) => {
  return (
    <FormControlLabel
      sx={{ flex: 1 }}
      label="Valeur"
      labelPlacement="start"
      control={<Checkbox color="primary" checked={(item.value as boolean) || false} indeterminate={item.value == null} onChange={(e) => onChange({ value: e.target.checked })} />}
    />
  );
};

const EnumEditor: FunctionComponent<ItemProps & { options: string[] }> = ({ options, item, onChange }) => {
  return (
    <Select sx={{ flex: 1 }} value={item.value as string} onChange={e => onChange({ value: e.target.value as string })}>
      {options.map(option => (
        <MenuItem key={option} value={option}>{option}</MenuItem>
      ))}
    </Select>
  );
};

function format(value: number | null) {
  return value === null ? '' : value.toString(10);
}

function parse(value: string, type: 'float' | 'int') {
  const number = type === 'float' ? parseFloat(value) : parseInt(value, 10);
  return isNaN(number) ? null : number;
}
