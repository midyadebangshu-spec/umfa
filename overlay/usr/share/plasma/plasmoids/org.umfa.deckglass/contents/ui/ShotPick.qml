// Is the newest file in Screenshots one that has just been taken? Only names that
// umfa-shot writes, so that a picture copied in there does not fly.
import QtQml

QtObject {
    property string last: ""
    function fresh(name, modified, now) {
        if (!/^Screenshot_\d{8}_\d{6}(_\d+)?\.png$/.test(name) || name === last || now - modified > 10000) return false
        last = name
        return true
    }
}
