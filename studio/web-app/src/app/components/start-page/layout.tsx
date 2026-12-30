import { FunctionComponent } from 'react';
import { styled } from '@mui/material/styles';

import Typography from '@mui/material/Typography';
import Link from '@mui/material/Link';

export const Container = styled('div')(({ theme }) => ({
  margin: theme.spacing(3),
  display: 'flex',
  flexDirection: 'column',
}));

const Item = styled('div')(({ theme }) => ({
  marginTop: theme.spacing(3),
}));

export const Section: FunctionComponent<{ title: string }> = ({ title }) => (
  <Item>
    <Typography variant="h6">{title}</Typography>
  </Item>
);

export const ItemLink: FunctionComponent<{ text: string; onClick: () => void }> = ({ text, onClick }) => (
  <Item>
    <Link component="button" variant="body1" sx={{ ml: 3 }} onClick={onClick}>
      {text}
    </Link>
  </Item>
);
