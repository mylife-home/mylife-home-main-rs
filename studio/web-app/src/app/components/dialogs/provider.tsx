import React, { FunctionComponent, PropsWithChildren, createRef } from 'react';
import { ModalProvider } from 'react-modal-hook';
import { SnackbarProvider, SnackbarKey } from 'notistack';
import { TransitionGroup } from 'react-transition-group'; // used by material-ui
import { useTheme } from '@mui/material/styles';
import IconButton from '@mui/material/IconButton';
import CloseIcon from '@mui/icons-material/Close';
import ErrorDialog from './error';
import ConnectingDialog from './connecting';

const DialogProvider: FunctionComponent<PropsWithChildren> = ({ children }) => {
  return (
    <SnackbarCustomizedProvider>
      <ModalProvider rootComponent={TransitionGroup}>
        <ErrorDialog />
        <ConnectingDialog />
        {children}
      </ModalProvider>
    </SnackbarCustomizedProvider>
  );
};

export default DialogProvider;

const SnackbarCustomizedProvider: FunctionComponent<PropsWithChildren> = ({ children }) => {
  const { typography } = useTheme();
  const notistackRef = createRef<SnackbarProvider>();

  const onClickDismiss = (key: SnackbarKey) => () => { 
    notistackRef.current.closeSnackbar(key);
  };

  return (
    <SnackbarProvider
      dense
      style={{ fontSize: typography.body2.fontSize }}
      anchorOrigin={{ vertical: 'top', horizontal: 'center' }}
      ref={notistackRef}
      action={(key) => (
        <IconButton onClick={onClickDismiss(key)} color='inherit'>
          <CloseIcon />
        </IconButton>
      )}
    >
      {children}
    </SnackbarProvider>
  );
};
