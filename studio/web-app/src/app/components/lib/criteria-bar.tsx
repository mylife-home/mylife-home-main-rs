import { styled } from '@mui/material/styles';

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
