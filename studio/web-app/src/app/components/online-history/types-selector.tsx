import React, { FunctionComponent, useMemo } from 'react';
import { makeStyles } from 'tss-react/mui';
import TextField from '@mui/material/TextField';
import Tooltip from '@mui/material/Tooltip';
import MenuItem from '@mui/material/MenuItem';
import Checkbox from '@mui/material/Checkbox';
import ListItemText from '@mui/material/ListItemText';
import ListItemIcon from '@mui/material/ListItemIcon';
            
import { HistoryItemType } from '../../store/online-history/types';
import { TypeIcon, TypeLabel } from './types';

const types: HistoryItemType[] = ['instance-set', 'instance-clear', 'component-set', 'component-clear', 'state-set'];
const typesSet = new Set(types);

const useStyles = makeStyles()((theme) => ({
  selector: {
    width: 150,
  },
  input: {
    height: '0.8rem'
  },
  chips: {
    display: 'flex',
  },
  chip: {
    margin: 2,
  },
  menuIcon: {
    // The width set by MenuItem is more specific than a single class
    '&&&': {
      minWidth: 30,
    },
  }
}));

type OnChange = (value: HistoryItemType[]) => void;

const TypesSelector: FunctionComponent<{ value: HistoryItemType[]; onChange: OnChange; }> = ({ value, onChange }) => {
  const { classes } = useStyles();

  const handleChange = (event: React.ChangeEvent<{ value: unknown }>) => {
    const value = event.target.value as HistoryItemType[];
    onChange(value.length === types.length ? null : value);
  };

  const valueSet = useMemo(() => value ? new Set(value) : typesSet, [value]);
  const selectValue = useMemo(() => Array.from(valueSet), [valueSet]);

  return (
    <TextField
      select
      className={classes.selector}
      label='Types'
      value={selectValue}
      onChange={handleChange}
      slotProps={{
        htmlInput: { className: classes.input },
        select: {
          multiple: true,
          renderValue: () => (
            <div className={classes.chips}>
              {types.filter(type => valueSet.has(type)).map((type) => (
                <div key={type} className={classes.chip}>
                  <Tooltip title={<TypeLabel type={type} />}>
                    <div>
                      <TypeIcon type={type} />
                    </div>
                  </Tooltip>
                </div>
              ))}
            </div>
          )
        }
      }}
    >
      {types.map((type) => (
        <MenuItem key={type} value={type}>
          <Checkbox checked={valueSet.has(type)} color='primary'/>

          <ListItemIcon className={classes.menuIcon}>
            <TypeIcon type={type} />
          </ListItemIcon>
          
          <ListItemText primary={<TypeLabel type={type} />} />
        </MenuItem>
      ))}
    </TextField>
  );
};

export default TypesSelector;
