import { FunctionComponent, useMemo } from 'react';
import { styled } from '@mui/material/styles';
import { Transition } from 'react-transition-group'; // used by material-ui
import DialogTitle, { DialogTitleProps } from '@mui/material/DialogTitle';
import List from '@mui/material/List';
import Typography from '@mui/material/Typography';

export const DialogText: FunctionComponent<{ value?: string; }> = ({ value }) => {
  const lines = useMemo(() => (value ||'').split('\n'), [value]);
  return (
    <>
      {lines.map((line, index) => (
        <Typography gutterBottom key={`${index}-${line}`} sx={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
          {line}
        </Typography>
      ))}
    </>
  );
};

export type TransitionProps = Transition<HTMLElement>['props'] & { in: boolean; };

export const DialogSeparator = styled('div')(({ theme }) => ({
  height: theme.spacing(8),
}));

/** List with a border, which scrolls when it is too long */
export const DialogList = styled(List)(({ theme }) => ({
  maxHeight: '50vh',
  overflowY: 'auto',
  border: `1px solid ${theme.palette.divider}`,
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
