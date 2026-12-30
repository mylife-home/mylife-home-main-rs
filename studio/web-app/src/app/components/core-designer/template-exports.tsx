import { FunctionComponent, useCallback, useMemo, useState } from 'react';
import { useSelector } from 'react-redux';
import Box from '@mui/material/Box';
import IconButton from '@mui/material/IconButton';
import Autocomplete from '@mui/material/Autocomplete';
import TextField from '@mui/material/TextField';
import Typography from '@mui/material/Typography';
import Tooltip from '@mui/material/Tooltip';
import SvgIcon from '@mui/material/SvgIcon';
import AddIcon from '@mui/icons-material/Add';

import { useAppDispatch } from '../lib/use-app-dispatch';
import { StateIcon, ActionIcon } from '../lib/icons';
import { Group, Item } from '../lib/properties-layout';
import { useTabSelector } from '../lib/use-tab-selector';
import DeleteButton from '../lib/delete-button';
import { AppState } from '../../store/types';
import { MemberType } from '../../store/core-designer/types';
import { getActiveTemplateId, getTemplate, getComponent, PropertyItem, getTemplateCandidateConfigExports, getTemplateCandidateMemberExports, getTemplateConfigItem, getTemplateMemberItem } from '../../store/core-designer/selectors';
import { setTemplateExport } from '../../store/core-designer/actions';
import { useClearTemplateExport } from './actions/behaviors';

const TemplateExports: FunctionComponent = () => {
  const template = useActiveTemplate();
  const configIds = useMemo(() => Object.keys(template.exports.config).sort(), [template]);
  const memberIds = useMemo(() => Object.keys(template.exports.members).sort(), [template]);
  const configList = useSelector((state: AppState) => getTemplateCandidateConfigExports(state, template.id));
  const memberList = useSelector((state: AppState) => getTemplateCandidateMemberExports(state, template.id));

  return (
    <div>
      <Group title="Configuration">
        {configIds.map(id => (<ConfigItem key={id} id={id} />))}

        <NewItem existingIds={configIds} propertyList={configList} exportType='config' />
      </Group>

      <Group title="Membres">
        {memberIds.map(id => (<MemberItem key={id} id={id} />))}

        <NewItem existingIds={memberIds} propertyList={memberList} exportType='member' />
      </Group>

    </div>
  );
};

export default TemplateExports;

const ConfigItem: FunctionComponent<{ id: string; }> = ({ id }) => {
  const template = useActiveTemplate();
  const configItem = template.exports.config[id];
  const component = useSelector((state: AppState) => getComponent(state, configItem.component));
  const configMeta = useSelector((state: AppState) => getTemplateConfigItem(state, template.id, id));

  return (
    <ExportItem
      id={id}
      description={configMeta.description}
      text={`${component.componentId}.${configItem.configName}`}
      type={configMeta.valueType}
      exportType='config'
    />
  );
};

const MemberItem: FunctionComponent<{ id: string; }> = ({ id }) => {
  const template = useActiveTemplate();
  const member = template.exports.members[id];
  const component = useSelector((state: AppState) => getComponent(state, member.component));
  const memberMeta = useSelector((state: AppState) => getTemplateMemberItem(state, template.id, id));
  const MemberIcon = getMemberIcon(memberMeta.memberType);

  return (
    <ExportItem
      id={id}
      description={memberMeta.description}
      icon={MemberIcon}
      text={`${component.componentId}.${member.member}`}
      type={memberMeta.valueType}
      exportType='member'
    />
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

const ExportItem: FunctionComponent<{ id: string; description: string | null; icon?: typeof SvgIcon; text: string; type: string; exportType: 'config' | 'member'; }> = ({ id, description, icon, text, type, exportType }) => {
  const Icon = icon;
  const clear = useClearTemplateExport(exportType, id);

  return (
    <Item title={
      <>
        {Icon && <Icon sx={{ mr: 1 }} />}
        {id}
      </>
    }>
      <Tooltip title={description || ''}>
        <Box sx={{ ml: 1, flex: 1, display: 'flex' }}>
          <Typography sx={{ flex: 1 }}>
            {text}
          </Typography>

          <Typography variant="overline">
            {type}
          </Typography>
        </Box>
      </Tooltip>

      <DeleteButton icon tooltip="Supprimer" onConfirmed={clear} />
    </Item>
  );
};

const NewItem: FunctionComponent<{ existingIds: string[]; propertyList: PropertyItem[]; exportType: 'config' | 'member'; }> = ({ existingIds, propertyList, exportType }) => {
  const [id, setId] = useState<string>('');
  const [property, setProperty] = useState<PropertyItem | null>(null);
  const { valid, reason } = useMemo(() => validateId(id, existingIds), [id, existingIds]);
  const dispatch = useAppDispatch();

  const onNewClick = useCallback(() => {
    if (!property) {
      return;
    }

    dispatch(setTemplateExport({ exportType, exportId: id, componentId: property.componentId, propertyName: property.propertyName }));
    setProperty(null);
    setId('');
  }, [dispatch, exportType, id, property, setProperty, setId]);

  return (
    <Item title={<TextField fullWidth value={id} onChange={(e) => setId(e.target.value)} error={!!reason} helperText={reason} />} noTitleTypography>
      
      <PropertySelector list={propertyList} value={property} onSelect={setProperty} />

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

const PropertySelector: FunctionComponent<{ list: PropertyItem[]; value: PropertyItem | null; onSelect: (value: PropertyItem | null) => void; }> = ({ list, value, onSelect }) => {
  const [inputValue, setInputValue] = useState('');

  return (
    <Autocomplete
      sx={{ ml: 1, flex: 1 }}
      value={value}
      onChange={(event, newValue: PropertyItem | null) => {
        onSelect(newValue);
        setInputValue('');
      }}
      inputValue={inputValue}
      onInputChange={(event, newInputValue) => {
        setInputValue(newInputValue);
      }}
      options={list}
      getOptionLabel={(option: PropertyItem) => `${option.componentName}.${option.propertyName}`}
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

function isOptionEqualToValue(option: PropertyItem, value: PropertyItem) {
  if (!option && !value) {
    return true;
  }

  if (!option || !value) {
    return false;
  }

  return option.componentId === value.componentId && option.propertyName === value.propertyName;
}

function useActiveTemplate() {
  const templateId = useTabSelector(getActiveTemplateId)!; // exports are only shown on a template
  return useSelector((state: AppState) => getTemplate(state, templateId));
}
