import React, { useCallback, useState } from 'react';
import { useModal } from 'react-modal-hook';
import Dialog from '@mui/material/Dialog';
import DialogTitle from '@mui/material/DialogTitle';
import DialogContent from '@mui/material/DialogContent';
import DialogActions from '@mui/material/DialogActions';
import Button from '@mui/material/Button';
import ListItem from '@mui/material/ListItem';
import ListItemText from '@mui/material/ListItemText';

import { ConfirmResult } from '../../dialogs/confirm';
import { TransitionProps, DialogText, DialogList, DialogSeparator } from '../../dialogs/common';
import { UiBreakingOperation } from '../../../api/project-manager';
import ElementPathBreadcrumbs from '../main-view/common/element-path-breadcrumbs';

export function useShowBreakingOperationsDialog() {
  const [breakingOperations, setBreakingOperations] = useState<UiBreakingOperation[]>([]);
  const [onResult, setOnResult] = useState<(value: ConfirmResult) => void>(); // set before the dialog is shown

  const [showModal, hideModal] = useModal(
    ({ in: open, onExited }: TransitionProps) => {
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
        <Dialog aria-labelledby="dialog-title" open={open} slotProps={{ transition: { onExited } }} onClose={cancel} scroll="paper" maxWidth="lg" fullWidth onKeyDown={handleKeyDown}>
          <DialogTitle id="dialog-title">Changements engendrés</DialogTitle>

          <DialogContent dividers>
            <DialogText value={'Importer les composants modifierait le projet :'} />

            <DialogList>
              {breakingOperations.map((breakingOperation, index) => (
                <React.Fragment key={index}>
                  <ListItem sx={{ py: 1 }}>
                    <ListItemText>
                      {getLabel(breakingOperation)}
                    </ListItemText>
                  </ListItem>

                  {breakingOperation.usage.map((usage, index) => (
                    <ListItem sx={{ py: 1, pl: 8 }} key={index}>
                      <ListItemText>
                        <ElementPathBreadcrumbs item={usage} />
                      </ListItemText>
                    </ListItem>
                  ))}
                </React.Fragment>
              ))}
            </DialogList>
            
            <DialogSeparator />
            <DialogText value={'Continuer ?'} />
          </DialogContent>

          <DialogActions>
            <Button color="primary" onClick={validate}>OK</Button>
            <Button onClick={cancel}>Annuler</Button>
          </DialogActions>
        </Dialog>
      );
    },
    [breakingOperations, onResult]
  );

  return useCallback(
    (breakingOperations: UiBreakingOperation[]) =>
      new Promise<ConfirmResult>((resolve) => {
        setBreakingOperations(breakingOperations);
        setOnResult(() => resolve); // else useState think resolve is a state updater

        showModal();
      }),
    [setBreakingOperations, setOnResult, showModal]
  );
}

function getLabel(breakingOperation: UiBreakingOperation) {
  switch(breakingOperation.operation) {
    case 'update': 
      return `Composant modifié : ${breakingOperation.componentId}`;
    case 'remove': 
      return `Composant supprimé : ${breakingOperation.componentId}`;
    default:
      return `<Operation inconnue> : ${breakingOperation.componentId}`;
  }
}
