import React, { FunctionComponent, useMemo } from 'react';
import { styled } from '@mui/material/styles';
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

const Chips = styled('div')(({ theme }) => ({
  display: 'flex',

  '& > div': {
    margin: theme.spacing(0.5),
  },
}));

const TypeItem = styled(MenuItem)({
  '& .MuiListItemIcon-root': {
    minWidth: 30,
  },
});

type OnChange = (value: HistoryItemType[] | null) => void; // null for all types

const TypesSelector: FunctionComponent<{ value: HistoryItemType[] | null; onChange: OnChange; }> = ({ value, onChange }) => {
  const handleChange = (event: React.ChangeEvent<{ value: unknown }>) => {
    const value = event.target.value as HistoryItemType[];
    onChange(value.length === types.length ? null : value);
  };

  const valueSet = useMemo(() => value ? new Set(value) : typesSet, [value]);
  const selectValue = useMemo(() => Array.from(valueSet), [valueSet]);

  return (
    <TextField
      select
      sx={{ width: 150 }}
      label='Types'
      value={selectValue}
      onChange={handleChange}
      slotProps={{
        select: {
          multiple: true,
          renderValue: () => (
            <Chips>
              {types.filter(type => valueSet.has(type)).map((type) => (
                <div key={type}>
                  <Tooltip title={<TypeLabel type={type} />}>
                    <div>
                      <TypeIcon type={type} />
                    </div>
                  </Tooltip>
                </div>
              ))}
            </Chips>
          )
        }
      }}
    >
      {types.map((type) => (
        <TypeItem key={type} value={type}>
          <Checkbox checked={valueSet.has(type)} color='primary'/>

          <ListItemIcon>
            <TypeIcon type={type} />
          </ListItemIcon>
          
          <ListItemText primary={<TypeLabel type={type} />} />
        </TypeItem>
      ))}
    </TextField>
  );
};

export default TypesSelector;
