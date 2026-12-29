import React, { FunctionComponent, useCallback } from 'react';
import { makeStyles } from 'tss-react/mui';
import { useSelector } from 'react-redux';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import SyncIcon from '@mui/icons-material/Sync';
import SyncProblemIcon from '@mui/icons-material/SyncProblem';

import { useAppDispatch } from '../lib/use-app-dispatch';
import { AppState } from '../../store/types';
import { getInstanceInfo } from '../../store/online-instances-view/selectors';
import { executeSystemRestart } from '../../store/online-instances-view/actions';

const useStyles = makeStyles()((theme) => ({
  container: {
    display: 'flex'
  }
}));

const Actions: FunctionComponent<{ instanceName: string }> = ({ instanceName }) => {
  const { classes } = useStyles();
  const instanceInfo = useInstanceInfo(instanceName)
  const executeSystemRestart = useExecuteSystemRestart(instanceName);

  if (!instanceInfo) {
    return null;
  }

  return (
    <div className={classes.container}>
      {instanceInfo.capabilities.includes('restart-api') && (
        <>
          <Tooltip title="Redémarrer">
            <IconButton onClick={() => executeSystemRestart(false)}>
              <SyncIcon />
            </IconButton>
          </Tooltip>

          <Tooltip title="Redémarrer en mode sans échec">
            <IconButton onClick={() => executeSystemRestart(true)}>
              <SyncProblemIcon />
            </IconButton>
          </Tooltip>
        </>
      )}
    </div>
  );
};

export default Actions;

function useInstanceInfo(instanceName: string) {
  return useSelector((appState: AppState) => getInstanceInfo(appState, instanceName));
}

function useExecuteSystemRestart(instanceName: string) {
  const dispatch = useAppDispatch();
  return useCallback((failSafe: boolean) => dispatch(executeSystemRestart({ instanceName, failSafe })), [dispatch, instanceName]);
}
