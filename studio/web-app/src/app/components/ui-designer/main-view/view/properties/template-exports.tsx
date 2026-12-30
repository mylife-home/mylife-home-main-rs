import React, { FunctionComponent, useCallback, useMemo, useState, useEffect } from 'react';
import { styled } from '@mui/material/styles';
import { useModal } from 'react-modal-hook';
import Box from '@mui/material/Box';
import IconButton from '@mui/material/IconButton';
import Autocomplete from '@mui/material/Autocomplete';
import TextField from '@mui/material/TextField';
import Typography from '@mui/material/Typography';
import Tooltip from '@mui/material/Tooltip';
import Dialog from '@mui/material/Dialog';
import DialogTitle from '@mui/material/DialogTitle';
import DialogContent from '@mui/material/DialogContent';
import DialogActions from '@mui/material/DialogActions';
import Button from '@mui/material/Button';
import AddIcon from '@mui/icons-material/Add';
import DeleteIcon from '@mui/icons-material/Delete';
import SettingsInputComponentIcon from '@mui/icons-material/SettingsInputComponent';

import { TransitionProps } from '../../../../dialogs/common';
import { StateIcon, ActionIcon } from '../../../../lib/icons';
import { Group, Item } from '../../../../lib/properties-layout';
import { useTabSelector } from '../../../../lib/use-tab-selector';
import DeleteButton from '../../../../lib/delete-button';
import { useFireAsync } from '../../../../lib/use-error-handling';
import { MemberType, type UiTemplateExport } from '../../../../../store/ui-designer/types';
import { MemberItem, makeGetTemplateCandidateExports, makeGetTemplateUsage } from '../../../../../store/ui-designer/selectors';
import { useTemplateState } from '../view-state';
import { useRemoveUsageConfirmDialog } from '../../common/remove-usage-confirm-dialog';

const BulkPatternRow = styled('div')(({ theme }) => ({
  display: 'flex',
  alignItems: 'center',

  '& > svg': {
    marginRight: theme.spacing(1),
  },

  '& > .MuiTypography-root': {
    width: 150,
  },
}));

const TemplateExports: FunctionComponent = () => {
  const { template, setBulkPatterns } = useTemplateState();
  const exportIds = useMemo(() => Object.keys(template.exports).sort(), [template.exports]);
  const fireAsync = useFireAsync();
  const showBulkPatternEditor = useBulkPatternEditor();

  const handleBulkPatternClick = () => fireAsync(async () => {
    const { status, bulkPatterns } = await showBulkPatternEditor(template.exports);
    if (status === 'ok') {
      setBulkPatterns(bulkPatterns);
    }
  });

  return (
    <Group title={
      <>
        Exports
        {exportIds.length > 0 && (
          <Tooltip title="Gérer les patterns l'association de bindings">
            <IconButton onClick={handleBulkPatternClick}>
              <SettingsInputComponentIcon />
            </IconButton>
          </Tooltip>
        )}
      </>
    }>
      {exportIds.map(id => (<ExportItem key={id} id={id} />))}

      <NewItem />
    </Group>
  );
};

export default TemplateExports;

const ExportItem: FunctionComponent<{ id: string; }> = ({ id }) => {
  const { template, clearExport } = useTemplateState();
  const { memberType, valueType } = template.exports[id];
  const Icon = getMemberIcon(memberType);
  const fireAsync = useFireAsync();
  const showRemoveUsageConfirmDialog = useRemoveUsageConfirmDialog();
  const getTemplateUsage = useMemo(() => makeGetTemplateUsage(), []);
  const usage = useTabSelector((state, tabId) => getTemplateUsage(state, tabId, template.id));

  const onRemove = () => {
    clearExport(id);
  };

  const onRemoveWithUsage = () => fireAsync(async () => {
    const { status } = await showRemoveUsageConfirmDialog({ 
      title: 'Supprimer l\'export',
      message: 'L\'export est utilisé :',
      usage
    });
    
    if (status === 'ok') {
      clearExport(id);
    }
  });

  return (
    <Item title={
      <>
        {Icon && <Icon sx={{ mr: 1 }} />}
        {id}
      </>
    }>
      <Box sx={{ ml: 1, flex: 1, display: 'flex' }}>
        <Typography variant="overline">
          {valueType}
        </Typography>
      </Box>

      {usage.length === 0 ? (
        <DeleteButton icon tooltip="Supprimer" onConfirmed={onRemove} />
      ) : (
        <Tooltip title="Supprimer">
          <IconButton sx={{ color: 'error.main' }} onClick={onRemoveWithUsage}>
            <DeleteIcon />
          </IconButton>
        </Tooltip>
      )}
    </Item>
  );
};

function getMemberIcon(memberType: MemberType) {
  switch (memberType) {
    case MemberType.STATE:
      return StateIcon;
    case MemberType.ACTION:
      return ActionIcon;
  }
}

const NewItem: FunctionComponent = () => {
  const { template, setExport } = useTemplateState();
  const existingIds = useMemo(() => Object.keys(template.exports).sort(), [template.exports]);
  const getTemplateCandidateExports = useMemo(() => makeGetTemplateCandidateExports(), []);
  const candidates = useTabSelector(getTemplateCandidateExports);
  const [id, setId] = useState<string>('');
  const [member, setMember] = useState<MemberItem | null>(null);
  const { valid, reason } = useMemo(() => validateId(id, existingIds), [id, existingIds]);

  const onNewClick = useCallback(() => {
    if (!member) {
      return;
    }

    setExport(id, member.memberType, member.valueType);
    setMember(null);
    setId('');
  }, [setExport, id, setId, member, setMember]);

  return (
    <Item title={<TextField fullWidth value={id} onChange={(e) => setId(e.target.value)} error={!!reason} helperText={reason} />} noTitleTypography>
      
      <MemberSelector list={candidates} value={member} onSelect={setMember} />

      <IconButton sx={{ color: 'success.main' }} onClick={onNewClick} disabled={!valid || !id}>
        <AddIcon />
      </IconButton>

    </Item>
  );
};

function validateId(value: string, existingIds: string[]): { valid: boolean, reason?: string } {
  if (!value) {
    return { valid: false };
  }

  if (existingIds.includes(value)) {
    return { valid: false, reason: 'Ce nom existe déjà' };
  }

  return { valid: true };
}

const MemberSelector: FunctionComponent<{ list: MemberItem[]; value: MemberItem | null; onSelect: (value: MemberItem | null) => void; }> = ({ list, value, onSelect }) => {
  const [inputValue, setInputValue] = useState('');

  return (
    <Autocomplete
      sx={{ ml: 1, flex: 1 }}
      value={value}
      onChange={(event, newValue: MemberItem | null) => {
        onSelect(newValue);
        setInputValue('');
      }}
      inputValue={inputValue}
      onInputChange={(event, newInputValue) => {
        setInputValue(newInputValue);
      }}
      options={list}
      getOptionLabel={(option: MemberItem) => `${option.memberType} - ${option.valueType}`}
      isOptionEqualToValue={isOptionEqualToValue}
      renderInput={(params) => (
        <TextField
          {...params}
          variant="outlined"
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

function isOptionEqualToValue(option: MemberItem, value: MemberItem) {
  if (!option && !value) {
    return true;
  }

  if (!option || !value) {
    return false;
  }

  return option.memberType === value.memberType && option.valueType === value.valueType;
}

type DialogResult = { status: 'ok'; bulkPatterns: { [exportId: string]: string; }; } | { status: 'cancel'; bulkPatterns?: undefined; };

function useBulkPatternEditor() {
  // both set before the dialog is shown
  const [initialExports, setInitialExports] = useState<{ [exportId: string]: UiTemplateExport; }>();
  const [onResult, setOnResult] = useState<(result: DialogResult) => void>();

  const [showModal, hideModal] = useModal(({ in: open, onExited }: TransitionProps) => {
    return (
      <BulkPatternDialog open={open} hideModal={hideModal} onExited={onExited} initialExports={initialExports!} onResult={onResult!} />
    );
  }, [initialExports, onResult]);

  return useCallback((initialExports: { [exportId: string]: UiTemplateExport; }) => new Promise<DialogResult>(resolve => {
    setInitialExports(initialExports);

    // else useState think resolve is a state updater
    setOnResult(() => resolve);

    showModal();
  }), [setInitialExports, setOnResult, showModal]);
}

interface BulkPatternDialogProps {
  open: boolean;
  hideModal: () => void;
  onExited?: () => void;
  initialExports: { [exportId: string]: UiTemplateExport; };
  onResult: (result: DialogResult) => void;
}

const BulkPatternDialog: FunctionComponent<BulkPatternDialogProps> = ({ open, hideModal, onExited, initialExports, onResult }) => {
  const [bulkPatterns, setBulkPatterns] = useState<{ [exportId: string]: string; }>({});

  const exportData = useMemo(() => Object.keys(initialExports).sort().map(exportId => {
    const data = initialExports[exportId];
    return { exportId, memberType: data.memberType, valueType: data.valueType };
  }), [initialExports]);

  useEffect(() => {
    const values: typeof bulkPatterns = {};
    for(const [exportId, { bulkPattern }] of Object.entries(initialExports)) {
      if (bulkPattern) {
        values[exportId] = bulkPattern;
      }
    }

    setBulkPatterns(values);
  }, [initialExports]);

  const updateBulkPattern = useCallback((exportId: string, pattern: string) => setBulkPatterns(bulkPatterns => ({ ...bulkPatterns, [exportId]: pattern })), [setBulkPatterns]);

  const cancel = () => {
    hideModal();
    onResult({ status: 'cancel' });
  };

  const validate = () => {
    hideModal();
    onResult({ status: 'ok', bulkPatterns });
  };

  return (
    <Dialog aria-labelledby="dialog-title" open={open} slotProps={{ transition: { onExited } }} onClose={cancel}>
      <DialogTitle id="dialog-title">Gestion des patterns de binding</DialogTitle>
    
      <DialogContent dividers>
        {exportData.map(({ exportId, memberType, valueType}) => {
          const value = bulkPatterns[exportId] || '';
          const Icon = getMemberIcon(memberType);

          const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
            updateBulkPattern(exportId, e.target.value);
          };
        
          return (
            <BulkPatternRow key={exportId}>
              <Icon />
              <Typography>{exportId}</Typography>
              <Typography variant="overline">{valueType}</Typography>
              
              <TextField
                variant="outlined"
                value={value}
                onChange={handleChange}
                fullWidth
              />
            </BulkPatternRow>
          );
        })}
      </DialogContent>
    
      <DialogActions>
        <Button color="primary" onClick={validate}>OK</Button>
        <Button onClick={cancel}>Annuler</Button>
      </DialogActions>
    </Dialog>
  );
};
