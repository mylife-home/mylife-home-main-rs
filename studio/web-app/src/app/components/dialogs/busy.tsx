import { FunctionComponent } from 'react';
import { useModal } from 'react-modal-hook';
import Dialog from '@mui/material/Dialog';
import Typography from '@mui/material/Typography';
import HourglassEmptyIcon from '@mui/icons-material/HourglassEmpty';
import { DialogTitleWithIcon, TransitionProps } from './common';

export const BusyDialog: FunctionComponent<{title: string; open?: boolean; }> = ({ title, open = true }) => (
  <Dialog aria-labelledby="dialog-title" open={open} scroll="paper" maxWidth="xs">
    <DialogTitleWithIcon id="dialog-title">
      <HourglassEmptyIcon />
      <Typography component="h2" variant="h6">{title}</Typography>
    </DialogTitleWithIcon>
  </Dialog>
);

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
