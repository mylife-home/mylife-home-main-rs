import React, { FunctionComponent, useCallback, useState } from 'react';
import { useSelector } from 'react-redux';
import { makeStyles } from 'tss-react/mui';
import Dialog from '@mui/material/Dialog';
import DialogTitle from '@mui/material/DialogTitle';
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
import { DialogText } from './common';
import { getError } from '../../store/status/selectors';
import { clearError } from '../../store/status/actions';

const useStyles = makeStyles()((theme) => ({
  title: {
    display: 'flex',
    alignItems: 'center',
    color: theme.palette.error.main,

    '& > svg': {
      marginRight: theme.spacing(2),
      fontSize: '1.4rem'
    },
  },
  textContainer: {
    display: 'flex',
    alignItems: 'flex-end',
  },
  text: {
    flex: 1,
  },
  divider: {
    marginTop: theme.spacing(2),
    marginBottom: theme.spacing(2),
  },
}));

const ErrorDialog: FunctionComponent = () => {
  const { classes } = useStyles();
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
      <DialogTitle component="div" id="dialog-title" className={classes.title}>
        <ErrorIcon />
        <Typography component="h2" variant="h6">{`Erreur`}</Typography>
      </DialogTitle>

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
  const { classes } = useStyles();
  const [open, setOpen] = useState(false);
  const handleClick = () => setOpen(value => !value);

  return (
    <DialogContent dividers>

      <div className = {classes.textContainer}>
        <div className={classes.text}>
          <DialogText value={error.message} />
        </div>

        <IconButton onClick={handleClick}>
          {open ? <ExpandLess /> : <ExpandMore />}
        </IconButton>
      </div>
      
      <Collapse in={open}>
        <Divider className={classes.divider} />
        <DialogText value={error.stack} />
      </Collapse>
    </DialogContent>
  );
};
