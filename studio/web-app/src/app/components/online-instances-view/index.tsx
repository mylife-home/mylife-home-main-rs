import { FunctionComponent, useMemo, useState } from 'react';
import { useSelector } from 'react-redux';

import { styled } from '@mui/material/styles';
import Divider from '@mui/material/Divider';

import { matchTextFilter } from '../lib/text-filter';
import { getInstancesInfos } from '../../store/online-instances-view/selectors';
import Criteria, { CriteriaDefinition, CriteriaOptions } from './criteria';
import List, { FollowedVersion } from './list';
import { compareText, findNewestVersion, getVersionGroupKey, groupByVersion, sortVersionNames } from './versions';

const Root = styled('div')({
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,
  display: 'flex',
  flexDirection: 'column',
});

const defaultCriteria: CriteriaDefinition = {
  text: '',
  type: null,
  hardware: null,
  capability: null,
  followed: null,
  versionGroup: null,
};

const OnlineInstancesView: FunctionComponent = () => {
  const [selectedCriteria, setCriteria] = useState(defaultCriteria);
  const { criteria, options, versionGroups, instances, followedVersion } = useData(selectedCriteria);

  return (
    <Root>
      <Criteria
        criteria={criteria}
        onChange={changes => setCriteria(prevState => ({ ...prevState, ...changes }))}
        options={options}
        versionGroups={versionGroups}
        count={instances.length}
      />

      <Divider />

      {/* new list on change, to sort by the followed version */}
      <List key={criteria.followed} data={instances} followedVersion={followedVersion} />
    </Root>
  );
};

export default OnlineInstancesView;

function useData(selectedCriteria: CriteriaDefinition) {
  const all = useSelector(getInstancesInfos);

  return useMemo(() => {
    const options: CriteriaOptions = {
      types: listValues(all.map(instance => instance.type)),
      hardwares: listValues(all.map(instance => instance.hardware.main)),
      capabilities: listValues(all.flatMap(instance => instance.capabilities)),
      versionNames: sortVersionNames(all.flatMap(instance => Object.keys(instance.versions))),
    };

    // An option can disappear with its last instance
    const { text } = selectedCriteria;
    const type = findOption(options.types, selectedCriteria.type);
    const hardware = findOption(options.hardwares, selectedCriteria.hardware);
    const capability = findOption(options.capabilities, selectedCriteria.capability);
    const followed = findOption(options.versionNames, selectedCriteria.followed);

    let instances = all.filter(instance =>
      (!text || matchTextFilter(instance.instanceName, text)) &&
      (!type || instance.type === type) &&
      (!hardware || instance.hardware.main === hardware) &&
      (!capability || instance.capabilities.includes(capability)) &&
      (!followed || instance.versions[followed])
    );

    const newest = followed && findNewestVersion(all, followed);
    const versionGroups = followed ? groupByVersion(instances, followed, newest) : [];
    const versionGroup = findOption(versionGroups.map(group => group.key), selectedCriteria.versionGroup);

    if (followed && versionGroup) {
      instances = instances.filter(instance => getVersionGroupKey(followed, instance.versions[followed]) === versionGroup);
    }

    const criteria: CriteriaDefinition = { text, type, hardware, capability, followed, versionGroup };
    const followedVersion: FollowedVersion | null = followed ? { name: followed, newest } : null;

    return { criteria, options, versionGroups, instances, followedVersion };
  }, [all, selectedCriteria]);
}

function listValues(values: string[]) {
  return Array.from(new Set(values.filter(value => value))).sort(compareText);
}

function findOption(options: string[], value: string | null) {
  return value !== null && options.includes(value) ? value : null;
}
