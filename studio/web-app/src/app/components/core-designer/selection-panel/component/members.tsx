import React, { FunctionComponent, useCallback, useState } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';
import Box from '@mui/material/Box';
import Typography from '@mui/material/Typography';
import Link from '@mui/material/Link';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import Popover from '@mui/material/Popover';
import TextField from '@mui/material/TextField';
import Autocomplete from '@mui/material/Autocomplete';
import AddIcon from '@mui/icons-material/Add';
import ArrowBackIcon from '@mui/icons-material/ArrowBack';
import ArrowForwardIcon from '@mui/icons-material/ArrowForward';

import { useAppDispatch } from '../../../lib/use-app-dispatch';
import { useTabSelector } from '../../../lib/use-tab-selector';
import { StateIcon, ActionIcon } from '../../../lib/icons';
import { Group, Item } from '../../../lib/properties-layout';
import { useSelectBinding } from '../../selection';
import { createBindingData } from '../../binding-tools';
import { AppState } from '../../../../store/types';
import * as types from '../../../../store/core-designer/types';
import { setBinding } from '../../../../store/core-designer/actions';
import { getBinding, getNewBindingHalfList, BindingHalf, getSelectedComponent, getComponentsMap } from '../../../../store/core-designer/selectors';
import { useComponentData } from './common';

const Members: FunctionComponent = () => {
  const { definition } = useComponentData();

  return (
    <Group title="Membres" collapse>
      {definition.stateIds.map(id => 
        <Member key={id} name={id} />
      )}

      {definition.actionIds.map(id => 
        <Member key={id} name={id} />
      )}
    </Group>
  );
};

export default Members;

const Member: FunctionComponent<{ name: string }> = ({ name }) => {
  const { component, definition } = useComponentData();
  const member = definition.members[name];
  const bindings = component.bindings[name];
  
  return (
    <>
      <Item multiline noTitleTypography title={
        <MemberTitle memberType={member.memberType} name={name} description={member.description} />
      }>
        <Typography>{member.valueType}</Typography>

        {bindings && bindings.map(id => 
          <MemberBinding key={id} id={id} memberType={member.memberType} />
        )}

        <NewBindingButton memberName={name} />

      </Item>

      <Separator />
    </>
  );
};

const MemberTitle: FunctionComponent<{ memberType: types.MemberType; name: string; description: string | null; }> = ({ memberType, name, description }) => {
  const MemberIcon = getMemberIcon(memberType);

  return (
    <Box sx={{ display: 'flex', flexDirection: 'column' }}>
      <Typography sx={{ display: 'flex' }}>
        <MemberIcon sx={{ mr: 1 }} />
        {name}
      </Typography>

      <Typography color="textSecondary">{description}</Typography>
    </Box>
  );
}

function getMemberIcon(memberType: types.MemberType) {
  switch (memberType) {
    case types.MemberType.STATE:
      return StateIcon;
    case types.MemberType.ACTION:
      return ActionIcon;
  }
}

const MemberBinding: FunctionComponent<{ id: string; memberType: types.MemberType }> = ({ id, memberType }) => {
  const selectBinding = useSelectBinding();
  const select = useCallback(() => selectBinding(id), [selectBinding, id]);
  const BindingIcon = getBindingIcon(memberType);
  const binding = useSelector(useCallback((state: AppState) => getBinding(state, id), [id]));
  const componentsMap = useSelector(getComponentsMap);

  return (
    <Link variant="body1" color="textPrimary" href="#" sx={{ display: 'flex' }} onClick={select}>
      <BindingIcon />
      {getBindingDisplay(binding, componentsMap, memberType)}
    </Link>
  );
};

function getBindingIcon(memberType: types.MemberType) {
  switch (memberType) {
    case types.MemberType.STATE:
      return ArrowForwardIcon;
    case types.MemberType.ACTION:
      return ArrowBackIcon;
  }
}

function getBindingDisplay(binding: types.Binding, componentsMap: { [id: string]: types.Component }, memberType: types.MemberType) {
  switch (memberType) {
    case types.MemberType.STATE: {
      const { componentId } = componentsMap[binding.targetComponent];
      return `${componentId}.${binding.targetAction}`;
    }
    
    case types.MemberType.ACTION: {
      const { componentId } = componentsMap[binding.sourceComponent];
      return `${componentId}.${binding.sourceState}`;
    }
  }
}

const NewBindingButton: FunctionComponent<{ memberName: string; }> = ({ memberName }) => {
  const [anchorEl, setAnchorEl] = useState<HTMLButtonElement | null>(null);

  const handleClick = (event: React.MouseEvent<HTMLButtonElement>) => {
    setAnchorEl(event.currentTarget);
  };

  const handleClose = () => {
    setAnchorEl(null);
  };

  return (
    <>

      <Tooltip title="Nouveau binding">
        <IconButton sx={{ alignSelf: 'flex-start', color: 'success.main', p: 0.5, m: -0.5 }} onClick={handleClick}>
          <AddIcon />
        </IconButton>
      </Tooltip>

      <Popover
        open={!!anchorEl}
        anchorEl={anchorEl}
        onClose={handleClose}
        anchorOrigin={{
          vertical: 'center',
          horizontal: 'right',
        }}
        transformOrigin={{
          vertical: 'center',
          horizontal: 'left',
        }}
      >
        <NewBindingPopoverContent memberName={memberName} onClose={handleClose} />
      </Popover>
    </>
  );
};

const NewBindingPopoverContent: FunctionComponent<{ memberName: string; onClose: () => void; }> = ({ memberName, onClose }) => {
  const componentId = useTabSelector(getSelectedComponent)!; // the panel is only shown with a selected component
  const list = useTabSelector((state, tabId) => getNewBindingHalfList(state, tabId, componentId, memberName));
  const newBinding = useNewBinding(memberName);

  const onSelect = (value: BindingHalf) => {
    newBinding(value);
    onClose();
  };

  return (
    <Box sx={{ p: 2 }}>
      <NewBindingSelector list={list} onSelect={onSelect} />
    </Box>
  );
};

const NewBindingSelector: FunctionComponent<{ list: BindingHalf[]; onSelect: (value: BindingHalf) => void; }> = ({ list, onSelect }) => {
  const [inputValue, setInputValue] = useState('');

  return (
    <Autocomplete
      sx={{ width: 300 }}
      value={null}
      onChange={(event, newValue: BindingHalf | null) => {
        if (newValue) {
          onSelect(newValue);
        }
        setInputValue('');
      }}
      inputValue={inputValue}
      onInputChange={(event, newInputValue) => {
        setInputValue(newInputValue);
      }}
      options={list}
      getOptionLabel={(option: BindingHalf) => `${option.componentName}.${option.memberName}`}
      isOptionEqualToValue={isOptionEqualToValue}
      renderInput={(params) => (
        <TextField
          {...params}
          variant="outlined"
          label="Nouveau binding"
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

function isOptionEqualToValue(option: BindingHalf, value: BindingHalf) {
  if (!option && !value) {
    return true;
  }

  if (!option || !value) {
    return false;
  }

  return option.componentId === value.componentId && option.memberName === value.memberName;
}

function useNewBinding(memberName: string) {
  const dispatch = useAppDispatch();
  const { component, definition } = useComponentData();
  const member = definition.members[memberName];

  return useCallback((newValue: BindingHalf) => {
    const binding = createBindingData(component.id, memberName, member.memberType, newValue);
    dispatch(setBinding({ binding }));
  }, [dispatch, component.id, memberName]);
}

const Separator = styled('div')(({ theme }) => ({
  width: '100%',
  height: theme.spacing(5),
}));
