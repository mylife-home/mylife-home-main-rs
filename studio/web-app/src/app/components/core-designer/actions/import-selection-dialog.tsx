import React, { FunctionComponent, useCallback, useState } from 'react';
import { useSelector } from 'react-redux';
import { useModal } from 'react-modal-hook';
import Dialog from '@mui/material/Dialog';
import DialogTitle from '@mui/material/DialogTitle';
import DialogContent from '@mui/material/DialogContent';
import DialogActions from '@mui/material/DialogActions';
import Button from '@mui/material/Button';
import ListItemButton from '@mui/material/ListItemButton';
import ListItemText from '@mui/material/ListItemText';
import FormGroup from '@mui/material/FormGroup';
import FormControlLabel from '@mui/material/FormControlLabel';
import Checkbox from '@mui/material/Checkbox';
import RadioGroup from '@mui/material/RadioGroup';
import Radio from '@mui/material/Radio';

import { TransitionProps, DialogText, DialogList, DialogSeparator } from '../../dialogs/common';
import { AppState } from '../../../store/types';
import { getCoreProjectsIds, getCoreProjectInfo, countCoreProjectComponents } from '../../../store/projects-list/selectors';
import { ImportFromOnlineConfig, ImportFromProjectConfig } from '../../../store/core-designer/types';

const DEFAULT_CONFIG: ImportFromProjectConfig = { projectId: '', importPlugins: false, importComponents: null };

type DialogResult<TConfig> = { status: 'ok'; config: TConfig; } | { status: 'cancel'; config?: undefined; };
type ImportFromOnlineDialogResult = DialogResult<ImportFromOnlineConfig>;
type ImportFromProjectDialogResult = DialogResult<ImportFromProjectConfig>;

export function useImportFromOnlineSelectionDialog() {
  const showDialog = useImportSelectionDialog(false, false);

  return useCallback(async () => {
    const result = await showDialog();
    return convertResult(result);
  }, [showDialog]);
}

function convertResult(result: ImportFromProjectDialogResult): ImportFromOnlineDialogResult {
  if (result.status !== 'ok') {
    return result;
  }

  // drop projectId, convert importComponents
  const { projectId, importComponents, ...config } = result.config;
  return { status: 'ok', config: { ...config, importComponents: !!importComponents } };
}

export function useImportFromProjectSelectionDialog() {
  return useImportSelectionDialog(true, true);
}

export function useImportSelectionDialog(showProjectSelection: boolean, showImportComponentsType: boolean) {
  const [onResult, setOnResult] = useState<(result: ImportFromProjectDialogResult) => void>(); // set before the dialog is shown

  const [showModal, hideModal] = useModal(
    ({ in: open, onExited }: TransitionProps) => {
      const ids = useSelector(getCoreProjectsIds);
      const [config, updateConfig] = useState(DEFAULT_CONFIG);

      const createSelectHandler = (projectId: string) => () => {
        updateConfig(config => ({ ...config, projectId }));
      };

      const handleRadioChange = (event: React.ChangeEvent<HTMLInputElement>) => {
        const importComponents = (event.target as HTMLInputElement).value as ImportFromProjectConfig['importComponents'];
        updateConfig(config => ({ ...config, importComponents }));
      }

      const cancel = () => {
        hideModal();
        onResult!({ status: 'cancel' });
      };
  
      const validate = () => {
        if (isConfigValid(config, showProjectSelection)) {
          hideModal();
          onResult!({ status: 'ok', config });
        }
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
          <DialogTitle id="dialog-title">Sélection de projet</DialogTitle>

          <DialogContent dividers>
            {showProjectSelection && (
              <>
                <DialogText value={'Sélectionner un projet à partir duquel importer'} />

                <DialogList>
                  {ids.map((id) => (
                    <ProjectItem key={id} id={id} onSelect={createSelectHandler(id)} selected={config.projectId === id} />
                  ))}
                </DialogList>

                <DialogSeparator />
              </>
            )}

            <DialogText value={'Sélectionner les éléments à importer'} />
            <FormGroup>
              <CheckBoxWithLabel label="Importer les plugins" value={config.importPlugins} onChange={importPlugins => updateConfig(config => ({ ...config, importPlugins}))} />
              <CheckBoxWithLabel label="Importer les composants" value={!!config.importComponents} onChange={value => updateConfig(config => ({ ...config, importComponents: (value ? 'external' : null)}))} />
              {showImportComponentsType && (
                <RadioGroup sx={{ pl: 4 }} value={config.importComponents} onChange={handleRadioChange}>
                  <FormControlLabel disabled={!config.importComponents} value={'external'} control={<Radio color='primary' />} label="Comme externes (ex: depuis un projet de composants drivers)" />
                  <FormControlLabel disabled={!config.importComponents} value={'standard'} control={<Radio color='primary' />} label="Comme normaux (ex: pour fusionner 2 projets)" />
                </RadioGroup>
              )}
            </FormGroup>
          </DialogContent>

          <DialogActions>
            <Button color="primary" onClick={validate} disabled={!isConfigValid(config, showProjectSelection)}>OK</Button>
            <Button onClick={cancel}>Annuler</Button>
          </DialogActions>
        </Dialog>
      );
    },
    [onResult, showProjectSelection]
  );

  return useCallback(
    () =>
      new Promise<ImportFromProjectDialogResult>((resolve) => {
        setOnResult(() => resolve); // else useState think resolve is a state updater

        showModal();
      }),
    [setOnResult, showModal]
  );
}

const CheckBoxWithLabel: FunctionComponent<{ label: string; value: boolean; onChange: (newValue: boolean) => void }> = ({ label, value, onChange }) => (
  <FormControlLabel label={label} control={<Checkbox color='primary' checked={value} onChange={e => onChange(e.target.checked)} />} />
);

const ProjectItem: FunctionComponent<{ id: string; selected: boolean; onSelect: () => void }> = ({ id, selected, onSelect }) => {
  const info = useSelector((state: AppState) => getCoreProjectInfo(state, id));

  return (
    <ListItemButton onClick={onSelect} selected={selected}>
      <ListItemText primary={id} secondary={`${info.pluginsCount} plugins, ${countCoreProjectComponents(info)} composants`} />
    </ListItemButton>
  );
};

function isConfigValid(config: ImportFromProjectConfig, showProjectSelection: boolean) {
  return (!showProjectSelection || config.projectId) && (config.importComponents || config.importPlugins);
}
