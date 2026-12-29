import React, { FunctionComponent, useCallback, useMemo, useState } from 'react';
import { useSelector } from 'react-redux';
import { makeStyles } from 'tss-react/mui';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import Popover from '@mui/material/Popover';
import TextField from '@mui/material/TextField';
import Autocomplete from '@mui/material/Autocomplete';
import FileCopyIcon from '@mui/icons-material/FileCopy';

import { useAppDispatch } from '../../lib/use-app-dispatch';
import { useFireAsync } from '../../lib/use-error-handling';
import { useTabSelector } from '../../lib/use-tab-selector';
import { useSnackbar } from '../../dialogs/snackbar';
import { CopyComponentsStats } from '../../../store/core-designer/types';
import { getComponentsMap, getTemplatesMap, getTemplateIds } from '../../../store/core-designer/selectors';
import { copyComponentsToTemplate } from '../../../store/core-designer/actions';

interface CopyToTemplateButtonProps {
  componentsIds: string[];
}

const CopyToTemplateButton: FunctionComponent<CopyToTemplateButtonProps> = ({ componentsIds }) => {
  const componentsMap = useSelector(getComponentsMap);
  const [anchorEl, setAnchorEl] = useState<HTMLButtonElement>(null);

  const handleClick = (event: React.MouseEvent<HTMLButtonElement>) => {
    setAnchorEl(event.currentTarget);
  };

  const handleClose = () => {
    setAnchorEl(null);
  };

  const disabled = useMemo(() => {
    for (const id of componentsIds) {
      const component = componentsMap[id];
      if (component.definition.type === 'template' || component.external) {
        return true;
      }
    }

    return false;
  }, [componentsIds, componentsMap]);

  return (
    <>
      <Tooltip title="Copier les composants sélectionnés dans un template">
        <span>
          <IconButton onClick={handleClick} disabled={disabled}>
            <FileCopyIcon />
          </IconButton>
        </span>
      </Tooltip>

      <Popover
        open={!!anchorEl}
        anchorEl={anchorEl}
        onClose={handleClose}
        anchorOrigin={{ vertical: 'center', horizontal: 'right' }}
        transformOrigin={{ vertical: 'center', horizontal: 'left' }}
      >
        <TemplateSelectorPopoverContent componentsIds={componentsIds} onClose={handleClose} />
      </Popover>
    </>
  );
};

const useTemplateSelectorStyles = makeStyles({ name: 'properties-component-new-binding' })((theme) => ({
  container: {
    padding: theme.spacing(2),
  },
  selector: {
    width: 300
  }
}));

const TemplateSelectorPopoverContent: FunctionComponent<{ componentsIds: string[]; onClose: () => void; }> = ({ componentsIds, onClose }) => {
  const { classes } = useTemplateSelectorStyles();
  const list = useTabSelector((state, tabId) => getTemplateIds(state, tabId));
  const copyToTemplate = useCopyToTemplate();

  const onSelect = (templateId: string) => {
    copyToTemplate(componentsIds, templateId);
    onClose();
  };

  return (
    <div className={classes.container}>
      <TemplateSelector className={classes.selector} list={list} onSelect={onSelect} />
    </div>
  );
};

const TemplateSelector: FunctionComponent<{ className?: string; list: string[]; onSelect: (value: string) => void; }> = ({ className, list, onSelect }) => {
  const [inputValue, setInputValue] = useState('');
  const templatesMap = useSelector(getTemplatesMap);

  return (
    <Autocomplete
      className={className}
      value={null}
      onChange={(event, newValue: string) => {
        onSelect(newValue);
        setInputValue('');
      }}
      inputValue={inputValue}
      onInputChange={(event, newInputValue) => {
        setInputValue(newInputValue);
      }}
      options={list}
      getOptionLabel={(option: string) => templatesMap[option]?.templateId}
      renderInput={(params) => (
        <TextField
          {...params}
          variant="outlined"
          label="Template"
          slotProps={{
            ...params.slotProps,
            htmlInput: {
              ...params.slotProps.htmlInput,
              autoComplete: 'new-password', // disable autocomplete and autofill
            },
          }}
        />
      )}
    />
  );
};

export default CopyToTemplateButton;

function useCopyToTemplate() {
  const dispatch = useAppDispatch();
  const fireAsync = useFireAsync();
  const { enqueueSnackbar } = useSnackbar();
  return useCallback((componentsIds: string[], templateId: string) => {

    fireAsync(async () => {
      const stats = await dispatch(copyComponentsToTemplate({ componentsIds, templateId }));
      enqueueSnackbar(formatStats(stats), { variant: 'success' });
    });
  }, [dispatch, fireAsync, enqueueSnackbar]);
}

function formatStats(stats: CopyComponentsStats) {
  let message = stats.components > 1 ? `${stats.components} composants créés` : `${stats.components} composant créé`;

  if (stats.bindings) {
    message += stats.bindings > 1 ? `, ${stats.bindings} bindings créés` : `, ${stats.bindings} binding créé`;
  }

  return message;
}