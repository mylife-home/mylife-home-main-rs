import React, { FunctionComponent } from 'react';
import { useModal } from 'react-modal-hook';
import { makeStyles } from 'tss-react/mui';
import Dialog from '@mui/material/Dialog';
import DialogTitle from '@mui/material/DialogTitle';
import Typography from '@mui/material/Typography';
import HourglassEmptyIcon from '@mui/icons-material/HourglassEmpty';
import { TransitionProps } from './common';

const useStyles = makeStyles()((theme) => ({
  title: {
    display: 'flex',
    alignItems: 'center',

    '& > svg': {
      marginRight: theme.spacing(2),
      fontSize: '1.4rem'
    },
  },
}));

export const BusyDialog: FunctionComponent<{title: string; open?: boolean; }> = ({ title, open = true }) => {
  const { classes } = useStyles();

  return (
    <Dialog aria-labelledby="dialog-title" open={open} scroll="paper" maxWidth="xs">
      <DialogTitle component="div" id="dialog-title" className={classes.title}>
        <HourglassEmptyIcon />
        <Typography component="h2" variant="h6">{title}</Typography>
      </DialogTitle>
    </Dialog>
  );
};

export function useBusy(title: string) {
  const [show, hide] = useModal(({ in: open, onExited }: TransitionProps) => <BusyDialog title={title} open={open} />, [title]);

  return async (callback: () => Promise<unknown>) => {
    show();
    try {
      return await callback();
    } finally {
      hide();
    }
  }
}