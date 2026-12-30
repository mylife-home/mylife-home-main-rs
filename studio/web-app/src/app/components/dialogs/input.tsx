import React, { useState } from 'react';
import { useModal } from 'react-modal-hook';
import Dialog from '@mui/material/Dialog';
import DialogTitle from '@mui/material/DialogTitle';
import DialogContent from '@mui/material/DialogContent';
import DialogActions from '@mui/material/DialogActions';
import Button from '@mui/material/Button';
import TextField from '@mui/material/TextField';

import { TransitionProps, DialogText } from './common';

export type InputResult = { status: 'ok'; text: string; } | { status: 'cancel'; text?: undefined; };

export interface InputOptions {
  initialText?: string;
  title?: string;
  message?: string;
  label?: string;
  validator?: (text: string) => string | null | undefined; // returns the error, if any
}

export function useInputDialog() {
  const [text, setText] = useState('');
  // both set before the dialog is shown
  const [options, setOptions] = useState<Omit<InputOptions, 'initialText'>>();
  const [onResult, setOnResult] = useState<(value: InputResult) => void>();

  const [showModal, hideModal] = useModal(({ in: open, onExited }: TransitionProps) => {
    const { title, message, label, validator = () => null } = options!;
    
    const error = validator(text);

    const cancel = () => {
      hideModal();
      onResult!({ status: 'cancel' });
    };

    const validate = () => {
      if (error) {
        return;
      }

      hideModal();
      onResult!({ status: 'ok', text });
    };

    const handleKeyDown = (e: React.KeyboardEvent) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        validate();
      }
    };

    return (
      <Dialog aria-labelledby="dialog-title" open={open} slotProps={{ transition: { onExited } }} onClose={cancel} scroll="paper" maxWidth="sm" fullWidth>
        {title && <DialogTitle id="dialog-title">{title}</DialogTitle>}

        <DialogContent dividers>
          <DialogText value={message} />
          <TextField autoFocus fullWidth label={label} id="text" value={text} onChange={(e) => setText(e.target.value)} onKeyDown={handleKeyDown} error={!!error} helperText={error} />
        </DialogContent>

        <DialogActions>
          <Button color="primary" onClick={validate}>OK</Button>
          <Button onClick={cancel}>Annuler</Button>
        </DialogActions>
      </Dialog>
    );
  }, [options, text, setText, onResult]);

  return ({ initialText = '', title, message, label, validator }: InputOptions) => new Promise<InputResult>(resolve => {
    // force new object creation
    setOptions({ title, message, label, validator });
    setText(initialText);
    setOnResult(() => resolve); // else useState think resolve is a state updater

    showModal();
  });
}
