import React, { FunctionComponent, PropsWithChildren, ReactNode } from 'react';
import { styled } from '@mui/material/styles';
import Box from '@mui/material/Box';
import SvgIcon from '@mui/material/SvgIcon';
import Typography from '@mui/material/Typography';
import Divider from '@mui/material/Divider';

const TitleRoot = styled('div')(({ theme }) => ({
  display: 'flex',
  alignItems: 'center',
  marginBottom: theme.spacing(3),

  '&& *': {
    marginRight: theme.spacing(3),
  },
}));

export const Title: FunctionComponent<{ text: string; icon?: typeof SvgIcon }> = ({ text, icon }) => {
  const Icon = icon || React.Fragment;

  return (
    <TitleRoot>
      <Icon />
      <Typography variant="h6">{text}</Typography>
    </TitleRoot>
  );
};

const ContainerRoot = styled('div')({
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,

  display: 'flex',
  flexDirection: 'column',
});

const ContainerHeader = styled('div')(({ theme }) => ({
  display: 'flex',
  flexDirection: 'row',
  alignItems: 'baseline',
  margin: theme.spacing(3),

  '&& > *': {
    marginRight: theme.spacing(8),
  },
}));

export const Container: FunctionComponent<PropsWithChildren<{ title: ReactNode }>> = ({ title, children }) => (
  <ContainerRoot>
    <ContainerHeader>{title}</ContainerHeader>

    <Divider />

    <Box sx={{ flex: 1, overflowY: 'auto', position: 'relative' }}>{children}</Box>
  </ContainerRoot>
);
