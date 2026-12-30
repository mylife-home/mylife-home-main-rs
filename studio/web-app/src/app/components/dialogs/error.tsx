import React, { FunctionComponent, useCallback, useState } from 'react';
import { useSelector } from 'react-redux';
import Box from '@mui/material/Box';
import Dialog from '@mui/material/Dialog';
import DialogContent from '@mui/material/DialogContent';
import DialogActions from '@mui/material/DialogActions';
import Button from '@mui/material/Button';
import Collapse from '@mui/material/Collapse';
import Divider from '@mui/material/Divider';
import IconButton from '@mui/material/IconButton';
import Typography from '@mui/material/Typography';
import ErrorIcon from '@mui/icons-material/Error';
import ExpandLess from '@mui/icons-material/ExpandLess';
import ExpandMore from '@mui/icons-material/ExpandMore';

import { useAction } from '../lib/use-actions';
import { DialogText, DialogTitleWithIcon } from './common';
import { getError } from '../../store/status/selectors';
import { clearError } from '../../store/status/slice';

const ErrorDialog: FunctionComponent = () => {
  const error = useSelector(getError);
  const close = useAction(clearError);

  const onClose = useCallback((event: object, reason: string) => {
    if (reason !== 'backdropClick') {
      close();
    }
  }, [close]);

  if (!error) {
    return null;
  }

  const handleKeyDown = (e: React.KeyboardEvent) => {
    switch (e.key) {
      case 'Enter':
        e.preventDefault();
        close();
        break;
    }
  };

  return (
    <Dialog aria-labelledby="dialog-title" open={true} onClose={onClose} scroll="paper" maxWidth="sm" fullWidth onKeyDown={handleKeyDown}>
      <DialogTitleWithIcon id="dialog-title" sx={{ color: 'error.main' }}>
        <ErrorIcon />
        <Typography component="h2" variant="h6">{`Erreur`}</Typography>
      </DialogTitleWithIcon>

      <Content error={error} />

      <DialogActions>
        <Button color="primary" onClick={() => close()}>
          OK
        </Button>
      </DialogActions>
    </Dialog>
  );
};

export default ErrorDialog;

const Content: FunctionComponent<{ error: Error }> = ({ error }) => {
  const [open, setOpen] = useState(false);
  const handleClick = () => setOpen(value => !value);

  return (
    <DialogContent dividers>

      <Box sx={{ display: 'flex', alignItems: 'flex-end' }}>
        <Box sx={{ flex: 1 }}>
          <DialogText value={error.message} />
        </Box>

        <IconButton onClick={handleClick}>
          {open ? <ExpandLess /> : <ExpandMore />}
        </IconButton>
      </Box>
      
      <Collapse in={open}>
        <Divider sx={{ my: 2 }} />
        <DialogText value={error.stack} />
      </Collapse>
    </DialogContent>
  );
};
