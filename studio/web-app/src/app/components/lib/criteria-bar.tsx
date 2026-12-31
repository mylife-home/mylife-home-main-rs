import { FunctionComponent } from 'react';
import { styled } from '@mui/material/styles';
import MenuItem from '@mui/material/MenuItem';
import TextField from '@mui/material/TextField';

/** Fields in a row, used to filter a list */
const CriteriaBar = styled('div')(({ theme }) => ({
  display: 'flex',
  flexWrap: 'wrap',
  alignItems: 'center',
  columnGap: theme.spacing(6),
  rowGap: theme.spacing(1),
  padding: theme.spacing(1, 4),
}));

export default CriteriaBar;

/** Buttons which show only a part of the list */
export const CriteriaChips = styled('div')(({ theme }) => ({
  display: 'flex',
  flexWrap: 'wrap',
  gap: theme.spacing(2),
}));

/** At the end of the bar */
export const CriteriaSummary = styled('div')(({ theme }) => ({
  marginLeft: 'auto',
  display: 'flex',
  alignItems: 'center',
  gap: theme.spacing(2),
}));

interface CriteriaSelectorProps {
  label: string;
  emptyLabel: string;
  options: string[];
  value: string | null;
  onChange: (value: string | null) => void;
}

/** Field to choose one of the values found in the list, or none */
export const CriteriaSelector: FunctionComponent<CriteriaSelectorProps> = ({ label, emptyLabel, options, value, onChange }) => (
  <TextField
    select
    label={label}
    sx={{ width: '20ch' }}
    value={value ?? ''}
    onChange={e => onChange(e.target.value || null)}
    slotProps={{ inputLabel: { shrink: true }, select: { displayEmpty: true } }}
  >
    <MenuItem value="">{emptyLabel}</MenuItem>
    {options.map(option => (
      <MenuItem key={option} value={option}>{option}</MenuItem>
    ))}
  </TextField>
);
