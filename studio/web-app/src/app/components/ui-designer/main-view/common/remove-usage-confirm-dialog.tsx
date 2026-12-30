import React, { useState } from 'react';
import { useModal } from 'react-modal-hook';
import Dialog from '@mui/material/Dialog';
import DialogTitle from '@mui/material/DialogTitle';
import DialogContent from '@mui/material/DialogContent';
import DialogActions from '@mui/material/DialogActions';
import Button from '@mui/material/Button';
import ListItem from '@mui/material/ListItem';

import { TransitionProps, DialogText, DialogList } from '../../../dialogs/common';
import { ConfirmResult } from '../../../dialogs/confirm';
import { Usage } from '../../../../store/ui-designer/types';
import ElementPathBreadcrumbs from './element-path-breadcrumbs';

interface DialogOptions {
  title: string;
  message: string;
  usage: Usage;
}

export function useRemoveUsageConfirmDialog() {
  // both set before the dialog is shown
  const [options, setOptions] = useState<DialogOptions>();
  const [onResult, setOnResult] = useState<(value: ConfirmResult) => void>();

  const [showModal, hideModal] = useModal(({ in: open, onExited }: TransitionProps) => {
    const { title, message, usage } = options!;

    const cancel = () => {
      hideModal();
      onResult!({ status: 'cancel' });
    };

    const validate = () => {
      hideModal();
      onResult!({ status: 'ok' });
    };

    const handleKeyDown = (e: React.KeyboardEvent) => {
      switch (e.key) {
        case 'Enter':
          validate();
          break;
        
        case 'Escape':
          cancel();
          break;
      }
    };

    return (
      <Dialog aria-labelledby="dialog-title" open={open} slotProps={{ transition: { onExited } }} onClose={cancel} scroll="paper" maxWidth="sm" fullWidth onKeyDown={handleKeyDown}>
        <DialogTitle id="dialog-title">{title}</DialogTitle>

        <DialogContent dividers>
          <DialogText value={message} />

          <DialogList>
            {usage.map((item, index) => (
              <ListItem key={index}>
                <ElementPathBreadcrumbs item={item} />
              </ListItem>
            ))}
          </DialogList>

          <DialogText value="Supprimer quand même ?" />
        </DialogContent>

        <DialogActions>
          <Button color="primary" onClick={validate}>OK</Button>
          <Button onClick={cancel}>Annuler</Button>
        </DialogActions>
      </Dialog>
    );
  }, [options, onResult]);

  return ({ title, message, usage }: DialogOptions) => new Promise<ConfirmResult>(resolve => {
    setOptions({ title, message, usage });
    setOnResult(() => resolve); // else useState think resolve is a state updater

    showModal();
  });
}
