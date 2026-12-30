import { FunctionComponent, useMemo } from 'react';
import { useSelector } from 'react-redux';
import Autocomplete from '@mui/material/Autocomplete';
import TextField from '@mui/material/TextField';
import Typography from '@mui/material/Typography';

import { type AppState } from '../../../../store/types';
import { type Member, MemberType } from '../../../../api/component-model';
import { UiTemplate } from '../../../../store/ui-designer/types';
import { makeGetComponentsAndPlugins, getComponentsMap, getComponent } from '../../../../store/ui-designer/selectors';
import { TemplateIcon } from '../../../lib/icons';
import { useTabSelector } from '../../../lib/use-tab-selector';
import { useViewState } from '../view/view-state';

export interface ComponentAndMember {
  component: string | null; // null for a template export, or if unset
  member: string | null; // null if unset
}

export interface Option extends ComponentAndMember {
  type?: string; // not known on the current value
}

export interface ComponentMemberSelectorProps {
  nullable?: boolean;
  memberType: MemberType;
  filter?: (name: string, member: Member) => boolean;
  value: ComponentAndMember;
  onChange: (value: ComponentAndMember, memberType: string | undefined) => void;
}

const ComponentMemberSelector: FunctionComponent<ComponentMemberSelectorProps> = ({ nullable = false, memberType, filter = defaultFilter, value, onChange }) => {
  const options = useOptions(memberType, filter);
  const componentsMap = useSelector(getComponentsMap);

  const getOptionLabel = (option: Option) => {
    if (option.component) {
      return `${componentsMap[option.component].componentId}.${option.member}`;
    } else {
      return option.member + ' (export template)';
    }
  };

  return (
    <Autocomplete
      disableClearable={!nullable}
      sx={{ flex: 1 }}
      options={options}
      getOptionLabel={getOptionLabel}
      renderOption={({ key, ...props }, option: Option) => <li key={key} {...props}><OptionRenderer option={option} /></li>}
      isOptionEqualToValue={isOptionEqualToValue}
      renderInput={(params) => <TextField {...params} variant="outlined" />}
      value={trimInput(value)}
      onChange={(event: any, newValue: Option | null) => {
        onChange(formatOutput(newValue), newValue?.type);
      }}
    />
  );
};

export default ComponentMemberSelector;

const OptionRenderer: FunctionComponent<{ option: Option }> = ({ option }) => {
  const component = useSelector((state: AppState) => option.component ? getComponent(state, option.component) : undefined);
  const text = component ? `${component.componentId}.${option.member}` : option.member;

  return (
    <>
      {!component && (
        <TemplateIcon sx={{ mr: 1 }} />
      )}
      <Typography sx={{ flex: 1 }}>{text}</Typography>
      <Typography variant="overline">{option.type}</Typography>
    </>
  );
};

function defaultFilter() {
  return true;
}

function useOptions(memberType: MemberType, filter: (name: string, member: Member) => boolean) {
  const getComponentsAndPlugins = useMemo(() => makeGetComponentsAndPlugins(), []);
  const componentsAndPlugins = useTabSelector(getComponentsAndPlugins);
  const { viewType, view } = useViewState();

  return useMemo(() => {
    const list: Option[] = [];

    if (viewType === 'template') {
      // Also add template exports
      const template = view as UiTemplate;

      for (const [name, exportData] of Object.entries(template.exports)) {
        if (exportData.memberType === memberType && filter(name, { ...exportData, description: null })) {
          list.push({ component: null, member: name, type: exportData.valueType });
        }
      }
    }

    for (const { component, plugin } of componentsAndPlugins) {
      for (const [name, member] of Object.entries(plugin.members)) {
        if (member.memberType === memberType && filter(name, member)) {
          list.push({ component: component.id, member: name, type: member.valueType });
        }
      }
    }

    return list;

  }, [componentsAndPlugins, memberType, filter]);
}

function isOptionEqualToValue(option: Option, value: ComponentAndMember) {
  if (!option && !value) {
    return true;
  }

  if (!option || !value) {
    return false;
  }

  return option.component === value.component && option.member === value.member;
}

// Because of its storage in the model, values are always provided/expected, but can contain null values if unset.

function trimInput(value: ComponentAndMember): Option | null {
  return value.member ? value : null;
}

function formatOutput(value: Option | null): ComponentAndMember {
  return value || { component: null, member: null };
}
