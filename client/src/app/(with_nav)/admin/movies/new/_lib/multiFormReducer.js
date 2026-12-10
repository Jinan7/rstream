import { useReducer } from "react"
import { v4 } from "uuid"

const addFormInput = (dispatch, input) => {
    dispatch({type:"add", value:input})
}

const removeFormInput = (dispatch, id) => {
    dispatch({type:"delete", key:id})
}

const initialize = (dispatch, inputs) => {
    dispatch({type:"initialize", value:inputs})
}

const multiFormReducer = (state, action) => {

    switch (action.type) {

        case "add": {
            return [...state, {key:v4(), value:action.value}]
        }
        case "delete": {
            let newState = state.filter((d) => d.key != action.key)
            return newState
        }
        case "initialize": {
            
            let newState = []
            action.value.map((input) => {
                newState.push({key:v4(), value:input})
            })

            return newState
        }


    }
}

const useMultiFormReducer = (initial) => useReducer(multiFormReducer, initial)

export {addFormInput, removeFormInput, useMultiFormReducer, initialize}