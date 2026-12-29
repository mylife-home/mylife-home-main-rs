import React, { FunctionComponent, useMemo } from 'react';
import { makeStyles } from 'tss-react/mui';
import TextField from '@mui/material/TextField';
import Box from '@mui/material/Box';
import Checkbox from '@mui/material/Checkbox';
import FormControlLabel from '@mui/material/FormControlLabel';
import Select from '@mui/material/Select';
import MenuItem from '@mui/material/MenuItem';
import Slider from '@mui/material/Slider';

import { ControlDisplayMapItem } from '../../../../../api/ui-model';
import { useComponentStyles } from '../../../../lib/properties-layout';
import StringEditor from '../../common/string-editor';
import { parseType, Range, Enum } from '../../../../lib/member-types';

const useStyles = makeStyles({ name: 'properties-type-editor' })((theme) => ({
  floatEditorContainer: {
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',

    '&& > *': {
      flex: 1,
      marginLeft: theme.spacing(1),
      marginRight: theme.spacing(1),
    }
  },
}));


interface ItemProps {
  item: ControlDisplayMapItem;
  onChange: (props: Partial<ControlDisplayMapItem>) => void;
}

export interface TypeEditorProps extends ItemProps {
  valueType: string;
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

function useType(value: string) {
  return useMemo(() => (value ? parseType(value) : null), [value]);
}

const Unhandled: FunctionComponent<{ reason: string }> = ({ reason }) => {
  const { classes } = useComponentStyles();
  return (
    <Box sx={{ fontStyle: 'italic' }} className={classes.component}>
      ({reason})
    </Box>
  );
};

const RangeEditor: FunctionComponent<ItemProps & { min: number; max: number }> = ({ item, onChange, min, max }) => {
  const { classes: componentClasses } = useComponentStyles();
  const { classes, cx } = useStyles();
  const onSliderChange = (event: Event, newValue: number[]) => {
    const [min, max] = newValue;
    onChange({ min, max });
  };

  return (
    <div className={cx(componentClasses.component, classes.floatEditorContainer)}>
      <TextField label="min" value={format(item.min)} onChange={(e) => onChange({ min: parse(e.target.value, 'int') })} type="number" slotProps={{ htmlInput: { min, max } }} />
      <TextField label="max" value={format(item.max)} onChange={(e) => onChange({ max: parse(e.target.value, 'int') })} type="number" slotProps={{ htmlInput: { min, max } }} />
      <Slider min={min} max={max} value={[item.min, item.max]} onChange={onSliderChange} />
    </div>
  );
};

const TextEditor: FunctionComponent<ItemProps> = ({ item, onChange }) => {
  return <StringEditor value={item.value as string} onChange={value => onChange({ value })} />;
};

const FloatEditor: FunctionComponent<ItemProps> = ({ item, onChange }) => {
  const { classes: componentClasses } = useComponentStyles();
  const { classes, cx } = useStyles();
  return (
    <div className={cx(componentClasses.component, classes.floatEditorContainer)}>
      <TextField label="min" value={format(item.min)} onChange={(e) => onChange({ min: parse(e.target.value, 'float') })} type="number" />
      <TextField label="max" value={format(item.max)} onChange={(e) => onChange({ max: parse(e.target.value, 'float') })} type="number" />
    </div>
  );
};

const BoolEditor: FunctionComponent<ItemProps> = ({ item, onChange }) => {
  const { classes } = useComponentStyles();
  return (
    <FormControlLabel
      className={classes.component}
      label="Valeur"
      labelPlacement="start"
      control={<Checkbox color="primary" checked={(item.value as boolean) || false} indeterminate={item.value == null} onChange={(e) => onChange({ value: e.target.checked })} />}
    />
  );
};

const EnumEditor: FunctionComponent<ItemProps & { options: string[] }> = ({ options, item, onChange }) => {
  const { classes } = useComponentStyles();
  return (
    <Select className={classes.component} value={item.value as string} onChange={e => onChange({ value: e.target.value as string })}>
      {options.map(option => (
        <MenuItem key={option} value={option}>{option}</MenuItem>
      ))}
    </Select>
  );
};

function format(value: number) {
  return value === null ? '' : value.toString(10);
}

function parse(value: string, type: 'float' | 'int') {
  const number = type === 'float' ? parseFloat(value) : parseInt(value, 10);
  return isNaN(number) ? null : number;
}
