import React, { FunctionComponent, useCallback, useState } from 'react';
import { useSelector } from 'react-redux';
import { useModal } from 'react-modal-hook';
import { makeStyles } from 'tss-react/mui';
import Dialog from '@mui/material/Dialog';
import DialogTitle from '@mui/material/DialogTitle';
import DialogContent from '@mui/material/DialogContent';
import List from '@mui/material/List';
import ListItemButton from '@mui/material/ListItemButton';
import ListItemText from '@mui/material/ListItemText';

import { TransitionProps, DialogText } from '../../dialogs/common';
import type { AppState } from '../../../store/types';
import { getCoreProjectsIds, getCoreProjectInfo } from '../../../store/projects-list/selectors';
import { PluginUsage } from '../../../store/projects-list/types';

const useStyles = makeStyles()((theme) => ({
  list: {
    maxHeight: '50vh',
    overflowY: 'auto',
    border: `1px solid ${theme.palette.divider}`,
  },
}));

export function useProjectSelectionDialog() {
  const { classes } = useStyles();
  const [onResult, setOnResult] = useState<(projectId: string) => void>();

  const [showModal, hideModal] = useModal(
    ({ in: open, onExited }: TransitionProps) => {
      const ids = useSelector(getCoreProjectsIds);

      const close = () => {
        hideModal();
        onResult(null);
      };

      const createSelect = (projectId: string) => () => {
        hideModal();
        onResult(projectId);
      };

      const handleKeyDown = (e: React.KeyboardEvent) => {
        switch (e.key) {
          case 'Escape':
            close();
            break;
        }
      };

      return (
        <Dialog aria-labelledby="dialog-title" open={open} slotProps={{ transition: { onExited } }} onClose={close} scroll="paper" maxWidth="sm" fullWidth onKeyDown={handleKeyDown}>
          <DialogTitle id="dialog-title">Sélection de projet</DialogTitle>

          <DialogContent dividers>
            <DialogText value={'Sélectionner un projet à partir duquel importer les composants'} />

            <List className={classes.list}>
              {ids.map((id) => (
                <ProjectItem key={id} id={id} onSelect={createSelect(id)} />
              ))}
            </List>
          </DialogContent>
        </Dialog>
      );
    },
    [onResult]
  );

  return useCallback(
    () =>
      new Promise<string>((resolve) => {
        setOnResult(() => resolve); // else useState think resolve is a state updater

        showModal();
      }),
    [setOnResult, showModal]
  );
}

const ProjectItem: FunctionComponent<{ id: string; onSelect: () => void }> = ({ id, onSelect }) => {
  const info = useSelector((state: AppState) => getCoreProjectInfo(state, id));

  return (
    <ListItemButton onClick={onSelect}>
      <ListItemText primary={id} secondary={`${info.componentsCounts[PluginUsage.UI]} composants UI`} />
    </ListItemButton>
  );
};
