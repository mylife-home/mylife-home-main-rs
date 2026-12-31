import { FunctionComponent } from 'react';
import { styled } from '@mui/material/styles';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import SyncIcon from '@mui/icons-material/Sync';
import SyncProblemIcon from '@mui/icons-material/SyncProblem';

import { useConfirmDialog } from '../dialogs/confirm';
import { useAppDispatch } from '../lib/use-app-dispatch';
import { NamedInstanceInfo } from '../../store/online-instances-view/types';
import { executeSystemRestart } from '../../store/online-instances-view/slice';

const Root = styled('div')(({ theme }) => ({
  display: 'flex',

  '& .MuiIconButton-root': {
    margin: 0,
    padding: theme.spacing(1),
  },

  '& .MuiSvgIcon-root': {
    fontSize: 18,
  },
}));

const Actions: FunctionComponent<{ instance: NamedInstanceInfo }> = ({ instance: { instanceName, capabilities, offlineSince } }) => {
  const dispatch = useAppDispatch();
  const showConfirm = useConfirmDialog();

  const restart = async (failSafe: boolean) => {
    const title = failSafe ? 'Redémarrer en mode sans échec' : 'Redémarrer';
    const { status } = await showConfirm({ title, message: `Voulez-vous vraiment redémarrer l'instance '${instanceName}'${failSafe ? ' en mode sans échec' : ''} ?` });
    if (status === 'ok') {
      dispatch(executeSystemRestart({ instanceName, failSafe }));
    }
  };

  return offlineSince === null && capabilities.includes('restart-api') && (
    <Root>
      <Tooltip title="Redémarrer">
        <IconButton onClick={() => restart(false)}>
          <SyncIcon />
        </IconButton>
      </Tooltip>

      <Tooltip title="Redémarrer en mode sans échec">
        <IconButton onClick={() => restart(true)}>
          <SyncProblemIcon />
        </IconButton>
      </Tooltip>
    </Root>
  );
};

export default Actions;
