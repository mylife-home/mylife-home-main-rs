import { FunctionComponent, useMemo } from 'react';
import { styled } from '@mui/material/styles';
import { Transition } from 'react-transition-group'; // used by material-ui
import DialogTitle, { DialogTitleProps } from '@mui/material/DialogTitle';
import Typography from '@mui/material/Typography';

export const DialogText: FunctionComponent<{ value?: string; }> = ({ value }) => {
  const lines = useMemo(() => (value ||'').split('\n'), [value]);
  return (
    <>
      {lines.map((line, index) => (
        <Typography gutterBottom key={`${index}-${line}`}>
          {line.replace(/ /g, '\u00a0')}
        </Typography>
      ))}
    </>
  );
};

export type TransitionProps = Transition<HTMLElement>['props'];

export const DialogSeparator = styled('div')(({ theme }) => ({
  height: theme.spacing(8),
}));

/** Title made of an icon and a heading */
export const DialogTitleWithIcon = styled((props: DialogTitleProps) => <DialogTitle component="div" {...props} />)(({ theme }) => ({
  display: 'flex',
  alignItems: 'center',

  '& > svg': {
    marginRight: theme.spacing(2),
    fontSize: '1.4rem',
  },
}));
