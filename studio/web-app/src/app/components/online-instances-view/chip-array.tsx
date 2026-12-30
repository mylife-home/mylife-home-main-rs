import { FunctionComponent } from 'react';
import { styled } from '@mui/material/styles';
import Chip from '@mui/material/Chip';

const Root = styled('ul')(({ theme }) => ({
  display: 'flex',
  flexWrap: 'wrap',
  listStyle: 'none',
  padding: 0,
  margin: 0,
  gap: theme.spacing(1),
}));

const ChipArray: FunctionComponent<{ values: string[] }> = ({ values }) => {
  return (
    <Root>
      {values.map((item, index) => (
        <li key={index}>
          <Chip size='small' label={item} />
        </li>
      ))}
    </Root>
  );
};

export default ChipArray;
