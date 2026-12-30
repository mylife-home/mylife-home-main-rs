import { styled } from '@mui/material/styles';

/** Fields in a row, used to filter a list */
const CriteriaBar = styled('div')(({ theme }) => ({
  padding: theme.spacing(3),
  display: 'flex',
  flexDirection: 'row',

  '&& > *': {
    margin: theme.spacing(1, 3),
  },
}));

export default CriteriaBar;
